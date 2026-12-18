#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

use anyhow::{bail, Context, Result};
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use regxml::{
    event::{EventHandler, EventHandlerDecision, EventSeverity, FragmentEvent},
    include_schema, schema_file_name, AuidNamer, MxfFragmentBuilder, MxfFragmentOptions,
    PartitionTarget, RootMode, XmlSchemaBuilder, BASELINE_SCHEMA, BASELINE_SCHEMA_FILE,
    INCLUDE_SCHEMA_FILE, METADICT_SCHEMA, METADICT_SCHEMA_FILE,
};
use regxml_dict::{
    importer::import_registers, meta_dictionary::is_metadictionary,
    schema::validate_metadictionary, ClassDefinition, Definition, DefinitionResolver,
    LabelsRegister, MetaDictionary, MetaDictionaryCollection,
};
use smpte_types::Auid;

// ── Embedded SMPTE registers ──────────────────────────────────────────────────

const EMBEDDED_ELEMENTS: &[u8] = include_bytes!("../registers/Elements.xml");
const EMBEDDED_GROUPS: &[u8] = include_bytes!("../registers/Groups.xml");
const EMBEDDED_TYPES: &[u8] = include_bytes!("../registers/Types.xml");
const EMBEDDED_LABELS: &[u8] = include_bytes!("../registers/Labels.xml");

// ── LabelsNamer ───────────────────────────────────────────────────────────────

/// Wraps a [`LabelsRegister`] as an [`AuidNamer`] for use in
/// [`MxfFragmentOptions::auid_namer`].
struct LabelsNamer(LabelsRegister);

impl AuidNamer for LabelsNamer {
    fn name_of(&self, id: &Auid) -> Option<&str> {
        self.0.get(id)
    }
}

// ── Dictionaries ──────────────────────────────────────────────────────────────

/// The definitions given with `-d`: SMPTE registers (Elements, Groups,
/// Types), or metadictionaries as Java regxmllib's `XMLRegistersToDict`
/// writes them, so that a Java `RegXMLDump -d dicts/` works unchanged.
enum Dictionaries {
    Registers(MetaDictionary),
    Metadictionaries(MetaDictionaryCollection),
}

impl Dictionaries {
    fn load(paths: &[PathBuf], xml: &[Vec<u8>]) -> Result<Self> {
        let metadicts: Vec<bool> = xml.iter().map(|x| is_metadictionary(x)).collect();
        if metadicts.iter().all(|m| *m) {
            let mut coll = MetaDictionaryCollection::new();
            for (path, bytes) in paths.iter().zip(xml) {
                warn_nonconforming(path, bytes);
                let dict = MetaDictionary::from_xml(bytes)
                    .with_context(|| format!("reading metadictionary {path:?}"))?;
                coll.add(dict)
                    .with_context(|| format!("adding metadictionary {path:?}"))?;
            }
            tracing::debug!(files = paths.len(), "metadictionaries loaded");
            Ok(Dictionaries::Metadictionaries(coll))
        } else if metadicts.iter().any(|m| *m) {
            let names = |want: bool| {
                paths
                    .iter()
                    .zip(&metadicts)
                    .filter(|(_, m)| **m == want)
                    .map(|(p, _)| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            bail!(
                "-d mixes metadictionaries ({}) and SMPTE registers ({}); give one kind",
                names(true),
                names(false)
            )
        } else {
            let slices: Vec<&[u8]> = xml.iter().map(Vec::as_slice).collect();
            let dict = import_registers(&slices).context("importing SMPTE register XMLs")?;
            tracing::debug!(defs = dict.definition_count(), "registers loaded");
            Ok(Dictionaries::Registers(dict))
        }
    }
}

/// At most this many violations of one metadictionary are logged.
const MAX_LOGGED_VIOLATIONS: usize = 10;

/// Log, as warnings, where the metadictionary `xml` read from `path` does
/// not follow the metadictionary schema of ST 2001-1 (document elements
/// ST 2001-1a and ST 2001-1b). It is read all the same.
fn warn_nonconforming(path: &Path, xml: &[u8]) {
    let text = String::from_utf8_lossy(xml);
    let violations = match validate_metadictionary(&text) {
        Ok(v) => v,
        Err(e) => {
            tracing::warn!("{}: not checked against ST 2001-1a: {e}", path.display());
            return;
        }
    };
    for v in violations.iter().take(MAX_LOGGED_VIOLATIONS) {
        tracing::warn!("{}: does not conform to ST 2001-1a: {v}", path.display());
    }
    if violations.len() > MAX_LOGGED_VIOLATIONS {
        tracing::warn!(
            "{}: {} more violations of ST 2001-1a",
            path.display(),
            violations.len() - MAX_LOGGED_VIOLATIONS
        );
    }
}

impl DefinitionResolver for Dictionaries {
    fn get_definition(&self, id: &Auid) -> Option<&Definition> {
        match self {
            Dictionaries::Registers(d) => d.get_definition(id),
            Dictionaries::Metadictionaries(d) => d.get_definition(id),
        }
    }
    fn get_subclasses_of(&self, class: &ClassDefinition) -> Vec<Auid> {
        match self {
            Dictionaries::Registers(d) => d.get_subclasses_of(class),
            Dictionaries::Metadictionaries(d) => d.get_subclasses_of(class),
        }
    }
    fn get_members_of(&self, class: &ClassDefinition) -> Vec<Auid> {
        match self {
            Dictionaries::Registers(d) => d.get_members_of(class),
            Dictionaries::Metadictionaries(d) => d.get_members_of(class),
        }
    }
}

// ── Events ────────────────────────────────────────────────────────────────────

/// Logs each event of the conversion at its severity and goes on, as Java
/// RegXMLDump does (a fatal event stops the conversion with an error).
struct LogEvents;

impl EventHandler for LogEvents {
    fn handle(&mut self, e: &FragmentEvent) -> EventHandlerDecision {
        let at = if e.location.is_empty() {
            String::new()
        } else {
            format!(" ({})", e.location)
        };
        match e.severity {
            EventSeverity::Info => tracing::info!("{:?}: {}{at}", e.code, e.reason),
            EventSeverity::Warn => tracing::warn!("{:?}: {}{at}", e.code, e.reason),
            EventSeverity::Error => tracing::error!("{:?}: {}{at}", e.code, e.reason),
            EventSeverity::Fatal => {
                tracing::error!("{:?}: {}{at}", e.code, e.reason);
                return EventHandlerDecision::Abort;
            }
        }
        EventHandlerDecision::Continue
    }
}

// ── Path helpers ──────────────────────────────────────────────────────────────

/// Resolve an output path: if `path` is an existing directory, append
/// `default_filename`; otherwise use `path` as-is.
pub fn resolve_output(path: &Path, default_filename: &str) -> PathBuf {
    if path.is_dir() {
        path.join(default_filename)
    } else {
        path.to_path_buf()
    }
}

/// Expand a list of paths: directories are replaced by their contained
/// `*.xml` files (sorted); regular files are kept as-is.
pub fn expand_dict_paths(paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut result = Vec::new();
    for path in paths {
        if path.is_dir() {
            let mut entries: Vec<PathBuf> = std::fs::read_dir(path)
                .with_context(|| format!("reading directory {path:?}"))?
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("xml"))
                .collect();
            entries.sort();
            result.extend(entries);
        } else {
            result.push(path.clone());
        }
    }
    Ok(result)
}

// ── Public API ────────────────────────────────────────────────────────────────

/// Convert the header metadata of the MXF file `input` to RegXML, as Java
/// regxmllib's `RegXMLDump` does.
///
/// - `dict_paths` (`-d`): SMPTE registers (Elements, Groups, Types) or
///   metadictionaries, as files or directories of `*.xml`; empty for the
///   built-in registers.
/// - `label_paths` (`-l`): SMPTE Labels registers, whose names go in comments
///   after extendible enumeration values; empty for the built-in one.
/// - `output` (`-o`): the file to write; `None` for standard output.
/// - `partition` (`-header`, `-footer`, `-auto`) and `root_mode` (`-all`,
///   `-ed`): see [`PartitionTarget`] and [`RootMode`].
///
/// Events of the conversion are logged through `tracing`; a fatal event
/// stops it with an error.
///
/// ```
/// use std::path::Path;
/// use regxml::{PartitionTarget, RootMode};
/// use regxmllib_cli::run_regxml_dump;
///
/// # let input = concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources/test-mxf/audio1.mxf");
/// # let input = Path::new(input);
/// let output = std::env::temp_dir().join("regxmllib-cli-doctest-audio1.xml");
/// run_regxml_dump(&[], &[], input, Some(&output), PartitionTarget::Header, RootMode::Preface)?;
///
/// let xml = std::fs::read_to_string(&output)?;
/// assert!(xml.contains(":Preface "));
/// # std::fs::remove_file(&output)?;
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn run_regxml_dump(
    dict_paths: &[PathBuf],
    label_paths: &[PathBuf],
    input: &Path,
    output: Option<&Path>,
    partition: PartitionTarget,
    root_mode: RootMode,
) -> Result<()> {
    // Load dictionary: use embedded SMPTE registers if no -d provided.
    let dict = if dict_paths.is_empty() {
        tracing::debug!("using embedded SMPTE registers");
        Dictionaries::Registers(
            import_registers(&[EMBEDDED_ELEMENTS, EMBEDDED_GROUPS, EMBEDDED_TYPES])
                .context("loading embedded SMPTE registers")?,
        )
    } else {
        let paths = expand_dict_paths(dict_paths)?;
        let xml_bytes: Vec<Vec<u8>> = paths
            .iter()
            .map(|path| std::fs::read(path).with_context(|| format!("reading {path:?}")))
            .collect::<Result<_>>()?;
        Dictionaries::load(&paths, &xml_bytes)?
    };

    // Load labels: use embedded Labels.xml if no -l provided.
    let auid_namer: Option<Box<dyn AuidNamer>> = if label_paths.is_empty() {
        tracing::debug!("using embedded SMPTE labels");
        let reg =
            LabelsRegister::from_xml(EMBEDDED_LABELS).context("loading embedded SMPTE labels")?;
        Some(Box::new(LabelsNamer(reg)))
    } else {
        let label_paths = expand_dict_paths(label_paths)?;
        let mut merged = LabelsRegister::empty();
        for path in &label_paths {
            let xml = std::fs::read(path).with_context(|| format!("reading labels {path:?}"))?;
            let reg = LabelsRegister::from_xml(&xml)
                .with_context(|| format!("parsing labels register {path:?}"))?;
            merged = merged.merge(reg);
        }
        tracing::debug!(entries = merged.len(), "labels register loaded");
        Some(Box::new(LabelsNamer(merged)))
    };

    let file = File::open(input).with_context(|| format!("opening MXF file {input:?}"))?;
    let mut reader = BufReader::new(file);

    let options = MxfFragmentOptions {
        partition,
        root_mode,
        event_handler: Some(Box::new(LogEvents)),
        auid_namer,
    };

    match output {
        Some(path) => {
            let out =
                File::create(path).with_context(|| format!("creating output file {path:?}"))?;
            let mut writer = BufWriter::new(out);
            MxfFragmentBuilder::from_reader(&mut reader, &mut writer, &dict, options)
                .context("MXF to RegXML conversion")?;
            writer.flush().context("flushing output")?;
        }
        None => {
            let stdout = std::io::stdout();
            let mut writer = BufWriter::new(stdout.lock());
            MxfFragmentBuilder::from_reader(&mut reader, &mut writer, &dict, options)
                .context("MXF to RegXML conversion")?;
            writer.flush().context("flushing output")?;
        }
    }

    Ok(())
}

/// Convert SMPTE register XMLs to a metadictionary.
///
/// `output` may be a directory (writes `metadict.xml` inside it, Java compat)
/// or a file path.
pub fn run_xml_registers_to_dict(inputs: &[PathBuf], output: &Path) -> Result<()> {
    let output = resolve_output(output, "metadict.xml");
    let xml_bytes: Vec<Vec<u8>> = inputs
        .iter()
        .map(|path| std::fs::read(path).with_context(|| format!("reading {path:?}")))
        .collect::<Result<_>>()?;
    let slices: Vec<&[u8]> = xml_bytes.iter().map(|bytes| bytes.as_slice()).collect();

    let dict = import_registers(&slices).context("importing SMPTE register XMLs")?;
    eprintln!(
        "Imported {} definitions from {} register file(s)",
        dict.definition_count(),
        inputs.len()
    );

    let xml_out = dict.to_xml().context("serializing metadictionary to XML")?;

    let mut out = File::create(&output).with_context(|| format!("creating {output:?}"))?;
    out.write_all(&xml_out)
        .with_context(|| format!("writing {output:?}"))?;

    eprintln!(
        "Wrote metadictionary ({} bytes) to {:?}",
        xml_out.len(),
        output
    );

    Ok(())
}

/// Load the definitions given with `-d`, or the embedded SMPTE registers
/// if none, as one dictionary per namespace.
fn load_dictionaries_by_namespace(dict_paths: &[PathBuf]) -> Result<MetaDictionaryCollection> {
    let dict = if dict_paths.is_empty() {
        tracing::debug!("using embedded SMPTE registers");
        Dictionaries::Registers(
            import_registers(&[EMBEDDED_ELEMENTS, EMBEDDED_GROUPS, EMBEDDED_TYPES])
                .context("loading embedded SMPTE registers")?,
        )
    } else {
        let paths = expand_dict_paths(dict_paths)?;
        let xml_bytes: Vec<Vec<u8>> = paths
            .iter()
            .map(|path| std::fs::read(path).with_context(|| format!("reading {path:?}")))
            .collect::<Result<_>>()?;
        Dictionaries::load(&paths, &xml_bytes)?
    };
    match dict {
        Dictionaries::Metadictionaries(coll) => Ok(coll),
        Dictionaries::Registers(dict) => dict
            .split_by_namespace()
            .context("splitting the registers by namespace"),
    }
}

/// Generate the XML Schemas of the dictionaries given with `-d` (or of the
/// embedded SMPTE registers if none) into the directory `output`, as Java
/// regxmllib's `GenerateDictionaryXMLSchema`: one XSD per namespace, named
/// after its URI, `reg.xsd` (the baseline schema), `st2001-1a-2013.xsd`
/// (the metadictionary schema, which `reg.xsd` includes) and `include.xsd`
/// (which imports all of them). Registers are split by namespace first.
pub fn run_gen_dict_xsd(dict_paths: &[PathBuf], output: &Path) -> Result<()> {
    if !output.is_dir() {
        bail!("output {output:?} is not a directory");
    }
    let dicts = load_dictionaries_by_namespace(dict_paths)?;

    for (file, text) in [
        (BASELINE_SCHEMA_FILE, BASELINE_SCHEMA),
        (METADICT_SCHEMA_FILE, METADICT_SCHEMA),
    ] {
        std::fs::write(output.join(file), text)
            .with_context(|| format!("writing {file} in {output:?}"))?;
    }

    let mut builder = XmlSchemaBuilder::new(&dicts).with_event_handler(Box::new(LogEvents));
    let mut written: Vec<(String, String)> = Vec::new();
    for md in dicts.dictionaries() {
        if md.scheme_uri.is_empty() {
            bail!(
                "{} definitions have no namespace, so no target namespace for their XSD",
                md.definition_count()
            );
        }
        let fname = schema_file_name(&md.scheme_uri);
        let path = output.join(&fname);
        let mut doc = builder
            .from_dictionary(md)
            .with_context(|| format!("generating the XSD of {}", md.scheme_uri))?;
        doc.add_comment(format!("By: regxmllib-rs {}", env!("CARGO_PKG_VERSION")));
        doc.add_comment(format!("See: {}", env!("CARGO_PKG_REPOSITORY")));
        let out = File::create(&path).with_context(|| format!("creating {path:?}"))?;
        let mut writer = BufWriter::new(out);
        doc.write(&mut writer)
            .with_context(|| format!("writing {path:?}"))?;
        writer.flush().context("flushing output")?;
        written.push((md.scheme_uri.clone(), fname));
    }

    let include = include_schema(written.iter().map(|(ns, f)| (ns.as_str(), f.as_str())))
        .context("generating include.xsd")?;
    std::fs::write(output.join(INCLUDE_SCHEMA_FILE), include)
        .with_context(|| format!("writing {INCLUDE_SCHEMA_FILE} in {output:?}"))?;

    eprintln!(
        "Wrote {} schema(s), {BASELINE_SCHEMA_FILE}, {METADICT_SCHEMA_FILE} and \
         {INCLUDE_SCHEMA_FILE} to {output:?}",
        written.len()
    );
    Ok(())
}
