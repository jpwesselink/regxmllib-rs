> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.1/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.1/llms-full.txt.

# Embed the crates in Rust

Each layer of regxmllib-rs is a library crate on crates.io. Add the ones you
need; [Crates](/regxmllib-rs/v0.3.1/reference/crates.md) lists them and
[Layers and crates](/regxmllib-rs/v0.3.1/explanation/architecture.md) explains how they fit. The
examples below were compiled against version 0.3.0 and run on
`resources/test-mxf/video1.mxf`.

The library crates do not include the SMPTE registers; only the command
does. Ship the register files with your program, read them at run time, or
embed them with `include_bytes!`. The repository has a copy in
`resources/registers/`.

## Convert in memory

`MxfFragmentBuilder::from_reader` takes any `Read + Seek` input and any
`Write` output, so a byte slice and a `Vec<u8>` work:

```rust
use std::io::Cursor;

use regxml::{MxfFragmentBuilder, MxfFragmentOptions, PartitionTarget};
use regxml_dict::MetaDictionary;

/// The RegXML of the MXF file in `mxf`, from the header partition.
fn regxml_of(mxf: &[u8], dict: &MetaDictionary) -> Result<String, Box<dyn std::error::Error>> {
    let mut xml = Vec::new();
    let options = MxfFragmentOptions {
        partition: PartitionTarget::Header,
        ..Default::default()
    };
    MxfFragmentBuilder::from_reader(&mut Cursor::new(mxf), &mut xml, dict, options)?;
    Ok(String::from_utf8(xml)?)
}
```

Load `dict` once with `regxml_dict::importer::import_registers` and reuse it
for every file.

Options and their defaults:

| Field | Default | Meaning |
| - | - | - |
| `partition` | `PartitionTarget::Auto` | `Header`, `Footer`, or `Auto` (footer if it has header metadata, else header). The command's default is `Header`. |
| `root_mode` | `RootMode::Preface` | `Preface` for the whole tree, `EssenceDescriptor` for the first descriptor. |
| `event_handler` | `None` | Receives each event; see [Read the events](/regxmllib-rs/v0.3.1/how-to/events.md). |
| `auid_namer` | `None` | Names ULs in comments, for example from a `LabelsRegister`. |

## Use metadictionaries

Java regxmllib's metadictionaries, one per namespace, go into a
`MetaDictionaryCollection`, which the builder takes like a single
dictionary:

```rust
use regxml_dict::MetaDictionaryCollection;

let dicts = MetaDictionaryCollection::from_xml_slices(&[&md1, &md2, &md3])?;
```

## Generate XML Schemas

`XmlSchemaBuilder` writes one schema per dictionary. Split the registers by
namespace first, then write each schema, the baseline schema and
`include.xsd`, as the command does:

```rust
use std::fs::File;
use std::path::Path;

use regxml::{
    include_schema, schema_file_name, XmlSchemaBuilder, BASELINE_SCHEMA, BASELINE_SCHEMA_FILE,
    INCLUDE_SCHEMA_FILE,
};
use regxml_dict::importer::import_registers;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let elements = std::fs::read("registers/Elements.xml")?;
    let groups = std::fs::read("registers/Groups.xml")?;
    let types = std::fs::read("registers/Types.xml")?;
    // One dictionary per namespace: one XSD each.
    let dicts = import_registers(&[&elements, &groups, &types])?.split_by_namespace()?;

    let out = Path::new("xsd");
    std::fs::create_dir_all(out)?;
    std::fs::write(out.join(BASELINE_SCHEMA_FILE), BASELINE_SCHEMA)?;

    let mut builder = XmlSchemaBuilder::new(&dicts);
    let mut written = Vec::new();
    for dict in dicts.dictionaries() {
        let file = schema_file_name(&dict.scheme_uri);
        builder.from_dictionary(dict)?.write(File::create(out.join(&file))?)?;
        written.push((dict.scheme_uri.clone(), file));
    }
    let include = include_schema(written.iter().map(|(ns, f)| (ns.as_str(), f.as_str())))?;
    std::fs::write(out.join(INCLUDE_SCHEMA_FILE), include)?;
    Ok(())
}
```

It writes 29 schemas for the registers in the repository.

## Read MXF structure without RegXML

`smpte-mxf` and `smpte-klv` read the MXF file structure on their own. For
example, the header partition pack:

```rust
use std::fs::File;
use std::io::{BufReader, Seek, SeekFrom};

use smpte_klv::KlvStream;
use smpte_mxf::{seek_header_partition, PartitionPack};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut file = BufReader::new(File::open("video1.mxf")?);

    // Skips a run-in, if there is one; returns the offset of the pack.
    let offset = seek_header_partition(&mut file)?;
    file.seek(SeekFrom::Start(offset))?;

    let triplet = KlvStream::new(&mut file).read_triplet()?.ok_or("empty file")?;
    let pack = PartitionPack::from_triplet(&triplet)?.ok_or("not a partition pack")?;
    println!("{:?} {:?}, header metadata: {} bytes", pack.kind, pack.status, pack.header_byte_count);
    println!("operational pattern: {}", pack.operational_pattern);
    Ok(())
}
```

```
Header ClosedComplete, header metadata: 13025 bytes
operational pattern: urn:smpte:ul:060e2b34.04010101.0d010201.01010100
```

`seek_footer_partition` finds the footer partition the same way, from the
header's `FooterPartition` offset or, when that is zero, from the Random
Index Pack.

The API docs of each crate are on docs.rs; see [Crates](/regxmllib-rs/v0.3.1/reference/crates.md).
