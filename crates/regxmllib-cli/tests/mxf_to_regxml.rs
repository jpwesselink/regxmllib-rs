//! Golden-file integration tests: MXF → RegXML via MxfFragmentBuilder.
//! Each test converts an MXF file and compares the output leaf-by-leaf against
//! the Java reference RegXML output.
//!
//! Elements, attributes, text and comments are compared (see [`Node`]);
//! namespace prefixes (ns1/ns2 vs r0/r1) do not matter.

use std::{fs::File, io::BufReader, path::PathBuf};

use regxml::{MxfFragmentBuilder, MxfFragmentOptions};
use regxml_dict::importer::import_registers;

// ── XML comparison ───────────────────────────────────────────────────────────

/// One node of a RegXML document, as compared: names in Clark notation
/// (`{ns}local`), so prefixes do not matter; attributes sorted, namespace
/// declarations left out; text exact (references resolved), whitespace
/// between elements left out; comments kept, except the five of the
/// prologue (Created, From, Partition, By, See), which name the run.
#[derive(Debug, PartialEq)]
enum Node {
    Start(String, Vec<(String, String)>),
    Text(String),
    Comment(String),
    End,
}

fn clark(ns: quick_xml::name::ResolveResult, local: &str) -> String {
    use quick_xml::name::ResolveResult;
    match ns {
        ResolveResult::Bound(n) => format!("{{{}}}{local}", n.as_ref()),
        _ => local.to_owned(),
    }
}

fn nodes(xml: &[u8]) -> Vec<Node> {
    use quick_xml::{events::Event, NsReader};

    let mut reader = NsReader::from_reader(xml);
    let mut out = Vec::new();
    // Text, CDATA and references between two tags, unescaped once complete.
    let mut text = String::new();
    let flush = |text: &mut String, out: &mut Vec<Node>| {
        if !text.trim().is_empty() {
            let t = quick_xml::escape::unescape(text)
                .unwrap_or_else(|e| panic!("bad reference in {text:?}: {e}"))
                .into_owned();
            out.push(Node::Text(t));
        }
        text.clear();
    };
    let mut seen_root = false;
    loop {
        let (ns, event) = reader.read_resolved_event().expect("well-formed XML");
        match event {
            Event::Start(_) | Event::Empty(_) => {
                flush(&mut text, &mut out);
                seen_root = true;
                let (e, empty) = match &event {
                    Event::Start(e) => (e, false),
                    Event::Empty(e) => (e, true),
                    _ => unreachable!(),
                };
                let name = clark(ns, e.local_name().as_ref());
                let mut attrs: Vec<(String, String)> = e
                    .attributes()
                    .map(|a| a.expect("attribute"))
                    .filter(|a| {
                        let k: &str = a.key.as_ref();
                        k != "xmlns" && !k.starts_with("xmlns:")
                    })
                    .map(|a| {
                        let (ans, local) = reader.resolver().resolve_attribute(a.key);
                        let value = a
                            .normalized_value(quick_xml::XmlVersion::Explicit1_0)
                            .expect("attribute value")
                            .into_owned();
                        (clark(ans, local.as_ref()), value)
                    })
                    .collect();
                attrs.sort();
                out.push(Node::Start(name, attrs));
                if empty {
                    out.push(Node::End);
                }
            }
            Event::End(_) => {
                flush(&mut text, &mut out);
                out.push(Node::End);
            }
            Event::Text(t) => text.push_str(&t.into_inner()),
            Event::CData(t) => text.push_str(&quick_xml::escape::escape(t.into_inner().as_ref())),
            Event::GeneralRef(r) => {
                text.push('&');
                text.push_str(&r.into_inner());
                text.push(';');
            }
            Event::Comment(c) => {
                flush(&mut text, &mut out);
                if seen_root {
                    out.push(Node::Comment(c.into_inner().into_owned()));
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    out
}

/// The path of open elements before node `i`, for messages.
fn path_at(ns: &[Node], i: usize) -> String {
    let mut stack: Vec<&str> = Vec::new();
    for n in &ns[..i.min(ns.len())] {
        match n {
            Node::Start(name, _) => stack.push(name.rsplit('}').next().unwrap_or(name)),
            Node::End => {
                stack.pop();
            }
            _ => {}
        }
    }
    stack.join("/")
}

/// The differences between our output and the golden: the nodes only one
/// of them has, by a longest common subsequence, so that one missing node
/// is one difference and not a shift of everything after it.
fn differences(ours: &[Node], golden: &[Node]) -> Vec<String> {
    const MAX: usize = 40;
    let (n, m) = (golden.len(), ours.len());
    // lcs[i][j]: length of the LCS of golden[i..] and ours[j..].
    let mut lcs = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i][j] = if golden[i] == ours[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let mut diffs = Vec::new();
    let (mut i, mut j) = (0, 0);
    while (i < n || j < m) && diffs.len() < MAX {
        if i < n && j < m && golden[i] == ours[j] {
            i += 1;
            j += 1;
        } else if j < m && (i == n || lcs[i][j + 1] >= lcs[i + 1][j]) {
            diffs.push(format!(
                "only ours,   at {}: {:?}",
                path_at(ours, j),
                ours[j]
            ));
            j += 1;
        } else {
            diffs.push(format!(
                "only golden, at {}: {:?}",
                path_at(golden, i),
                golden[i]
            ));
            i += 1;
        }
    }
    if diffs.len() == MAX {
        diffs.push("…".into());
    }
    diffs
}

// ── Shared test infrastructure ───────────────────────────────────────────────

fn resources() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("resources")
}

fn read_bytes(path: &str) -> Vec<u8> {
    std::fs::read(resources().join(path)).expect("resource not found")
}

/// Convert `mxf_name.mxf` to RegXML and compare against `mxf_name.xml` golden.
fn run_golden(mxf_name: &str) {
    let types_xml = read_bytes("registers/Types.xml");
    let elements_xml = read_bytes("registers/Elements.xml");
    let groups_xml = read_bytes("registers/Groups.xml");

    let dict = import_registers(&[&types_xml, &elements_xml, &groups_xml])
        .expect("import_registers failed");

    let mxf_path = resources().join(format!("test-mxf/{mxf_name}.mxf"));
    let file = File::open(&mxf_path).unwrap_or_else(|_| panic!("MXF file not found: {mxf_path:?}"));
    let mut reader = BufReader::new(file);

    let mut xml_output = Vec::new();
    MxfFragmentBuilder::from_reader(
        &mut reader,
        &mut xml_output,
        &dict,
        MxfFragmentOptions::default(),
    )
    .unwrap_or_else(|e| panic!("MxfFragmentBuilder failed for {mxf_name}: {e}"));

    let golden_bytes = read_bytes(&format!("test-regxml/{mxf_name}.xml"));

    let diffs = differences(&nodes(&xml_output), &nodes(&golden_bytes));
    assert!(
        diffs.is_empty(),
        "{mxf_name}: output differs from the Java reference:\n{}",
        diffs.join("\n")
    );
}

// ── Golden-file tests ────────────────────────────────────────────────────────

#[test]
fn golden_audio1() {
    run_golden("audio1");
}

#[test]
fn golden_audio2() {
    run_golden("audio2");
}

#[test]
fn golden_class14() {
    run_golden("class14");
}

#[test]
fn golden_escape_chars() {
    run_golden("escape-chars");
}

#[test]
fn golden_indirect() {
    run_golden("indirect");
}

#[test]
fn golden_utf8_embedded_text() {
    run_golden("utf8_embedded_text");
}

#[test]
fn golden_video1() {
    run_golden("video1");
}

#[test]
fn golden_video2() {
    run_golden("video2");
}

// ── With the SMPTE labels ────────────────────────────────────────────────────

/// A comment naming a label (any comment but the one of an unknown property).
fn is_label(n: &Node) -> bool {
    matches!(n, Node::Comment(c) if !c.starts_with("Unknown property"))
}

/// With the labels register loaded (as the CLI does by default), the
/// output is the Java reference plus the name of each Extendible
/// Enumeration value as a comment after it: the value stays the UL (Java
/// FragmentBuilder applyRule5_3).
fn run_with_labels(mxf_name: &str) -> usize {
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{mxf_name}-labels.xml"));
    regxmllib_cli::run_regxml_dump(
        &[],
        &[],
        &resources().join(format!("test-mxf/{mxf_name}.mxf")),
        Some(&out),
        regxml::PartitionTarget::default(),
        regxml::RootMode::default(),
    )
    .unwrap();
    let ours = nodes(&std::fs::read(&out).unwrap());
    let golden = nodes(&read_bytes(&format!("test-regxml/{mxf_name}.xml")));

    let labels = ours.iter().filter(|n| is_label(n)).count();
    for (i, n) in ours.iter().enumerate() {
        if is_label(n) {
            assert!(
                matches!(ours.get(i - 1), Some(Node::Text(t)) if t.starts_with("urn:smpte:ul:")),
                "{mxf_name}: label {n:?} does not follow a UL"
            );
        }
    }
    let without: Vec<Node> = ours.into_iter().filter(|n| !is_label(n)).collect();
    let diffs = differences(&without, &golden);
    assert!(
        diffs.is_empty(),
        "{mxf_name}: with labels, output differs from the Java reference:\n{}",
        diffs.join("\n")
    );
    labels
}

#[test]
fn labels_name_extendible_enumeration_values_in_comments() {
    let names = [
        "audio1",
        "audio2",
        "class14",
        "escape-chars",
        "indirect",
        "utf8_embedded_text",
        "video1",
        "video2",
    ];
    let labels: usize = names.iter().map(|n| run_with_labels(n)).sum();
    assert!(labels > 0, "no Extendible Enumeration value named");
}

// ── With Java metadictionaries ───────────────────────────────────────────────

/// `-d` with the metadictionaries the Java tool writes (`XMLRegistersToDict`)
/// gives the Java reference output: the Java invocation
/// `RegXMLDump -d regxml-dicts/ -i file.mxf` works unchanged. (The built-in
/// labels add their comments, as without `-d`.)
#[test]
fn java_metadictionaries_give_the_reference_output() {
    for name in [
        "audio1",
        "audio2",
        "class14",
        "escape-chars",
        "indirect",
        "utf8_embedded_text",
        "video1",
        "video2",
    ] {
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-dicts.xml"));
        regxmllib_cli::run_regxml_dump(
            &[resources().join("regxml-dicts")],
            &[],
            &resources().join(format!("test-mxf/{name}.mxf")),
            Some(&out),
            regxml::PartitionTarget::default(),
            regxml::RootMode::default(),
        )
        .unwrap();
        let ours: Vec<Node> = nodes(&std::fs::read(&out).unwrap())
            .into_iter()
            .filter(|n| !is_label(n))
            .collect();
        let diffs = differences(
            &ours,
            &nodes(&read_bytes(&format!("test-regxml/{name}.xml"))),
        );
        assert!(
            diffs.is_empty(),
            "{name}: with the Java metadictionaries, output differs from the Java reference:\n{}",
            diffs.join("\n")
        );
    }
}

/// The Java invocation `RegXMLDump -d regxml-dicts/ -i file.mxf` (no
/// `-all`, no `-header`: they are the defaults) gives the reference output.
#[test]
fn the_java_command_line_works_unchanged() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_regxmllib-rs"))
        .arg("RegXMLDump")
        .arg("-d")
        .arg(resources().join("regxml-dicts"))
        .arg("-i")
        .arg(resources().join("test-mxf/video1.mxf"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ours: Vec<Node> = nodes(&out.stdout)
        .into_iter()
        .filter(|n| !is_label(n))
        .collect();
    let diffs = differences(&ours, &nodes(&read_bytes("test-regxml/video1.xml")));
    assert!(diffs.is_empty(), "{}", diffs.join("\n"));
}

/// A PrimaryPackage whose package is not in the file: the element stays
/// empty with Java's comment (FragmentBuilder applyRule4), instead of the
/// InstanceUID as text.
#[test]
fn a_missing_primary_package_is_named_in_a_comment() {
    let mut mxf = read_bytes("test-mxf/audio2.mxf");
    // Preface PrimaryPackage (header and footer): local tag 3B08, length
    // 16, the package's InstanceUID.
    let items: Vec<usize> = mxf
        .windows(4)
        .enumerate()
        .filter(|(_, w)| *w == [0x3b, 0x08, 0x00, 0x10])
        .map(|(i, _)| i)
        .collect();
    assert!(!items.is_empty(), "PrimaryPackage item");
    for at in items {
        mxf[at + 4] ^= 0xff;
    }
    let dict = import_registers(&[
        &read_bytes("registers/Types.xml"),
        &read_bytes("registers/Elements.xml"),
        &read_bytes("registers/Groups.xml"),
    ])
    .unwrap();
    let mut out = Vec::new();
    MxfFragmentBuilder::from_reader(
        &mut std::io::Cursor::new(mxf),
        &mut out,
        &dict,
        MxfFragmentOptions::default(),
    )
    .unwrap();
    let ns = nodes(&out);
    let i = ns
        .iter()
        .position(|n| matches!(n, Node::Start(name, _) if name.ends_with("}PrimaryPackage")))
        .expect("PrimaryPackage element");
    assert!(
        matches!(&ns[i + 1], Node::Comment(c) if c.starts_with("Target Primary Package with Instance UID ") && c.ends_with(" not found")),
        "{:?}",
        ns[i + 1]
    );
    assert_eq!(ns[i + 2], Node::End);
}

/// A metadictionary that does not follow the metadictionary schema of
/// ST 2001-1 (document element ST 2001-1a) is read all the same, with a
/// warning naming the violation. The Java metadictionaries follow it, so
/// they give none.
#[test]
fn a_nonconforming_metadictionary_gives_a_warning() {
    let dump = |dicts: &std::path::Path| {
        std::process::Command::new(env!("CARGO_BIN_EXE_regxmllib-rs"))
            .args(["RegXMLDump", "-d"])
            .arg(dicts)
            .arg("-i")
            .arg(resources().join("test-mxf/video1.mxf"))
            .output()
            .unwrap()
    };
    let warning = "does not conform to ST 2001-1a";

    let out = dump(&resources().join("regxml-dicts"));
    assert!(out.status.success());
    assert!(!String::from_utf8_lossy(&out.stderr).contains(warning));

    // The same metadictionaries, one with a SchemeID that is not an AUID.
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("nonconforming-dicts");
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    std::fs::create_dir_all(&dir).unwrap();
    for e in std::fs::read_dir(resources().join("regxml-dicts")).unwrap() {
        let p = e.unwrap().path();
        std::fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
    }
    let bad = dir.join("www-smpte-ra-org-reg-395-2014.xml");
    let xml = std::fs::read_to_string(&bad).unwrap();
    let xml = xml.replacen("<SchemeID>urn:uuid:", "<SchemeID>uuid:", 1);
    std::fs::write(&bad, xml).unwrap();

    let out = dump(&dir);
    assert!(out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    let warnings: Vec<_> = stderr.lines().filter(|l| l.contains(warning)).collect();
    assert_eq!(warnings.len(), 1, "{stderr}");
    assert!(
        warnings[0].contains("www-smpte-ra-org-reg-395-2014.xml") && warnings[0].contains("uuid:"),
        "{stderr}"
    );
    let ours: Vec<Node> = nodes(&out.stdout)
        .into_iter()
        .filter(|n| !is_label(n))
        .collect();
    let diffs = differences(&ours, &nodes(&read_bytes("test-regxml/video1.xml")));
    assert!(diffs.is_empty(), "{}", diffs.join("\n"));
}
