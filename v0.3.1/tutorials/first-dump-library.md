> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.1/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.1/llms-full.txt.

# RegXML from Rust code

In this tutorial you write a small Rust program that converts an MXF file to
RegXML, the same conversion as `regxmllib-rs RegXMLDump`. It takes about
fifteen minutes.

You need Rust 1.86 or later. It helps to have done
[Your first RegXML dump](/regxmllib-rs/v0.3.1/tutorials/first-dump.md) first.

## 1. Make a project

```bash
cargo new dump-regxml
cd dump-regxml
cargo add regxml regxml-dict
```

`regxml` does the conversion; `regxml-dict` reads the SMPTE registers that
give the names and types of everything in the file.

## 2. Get the registers and an MXF file

The library crates do not include the SMPTE registers (only the command
does). Copy them, and a test file, from the regxmllib-rs repository:

```bash
git clone https://github.com/jpwesselink/regxmllib-rs ../regxmllib-rs
cp -R ../regxmllib-rs/resources/registers .
cp ../regxmllib-rs/resources/test-mxf/video1.mxf .
```

`registers/` now holds `Elements.xml`, `Groups.xml`, `Types.xml` and
`Labels.xml`.

## 3. Write the program

Replace `src/main.rs` with:

```rust
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};

use regxml::{MxfFragmentBuilder, MxfFragmentOptions, PartitionTarget, RootMode};
use regxml_dict::importer::import_registers;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The SMPTE registers: Elements, Groups and Types.
    let elements = std::fs::read("registers/Elements.xml")?;
    let groups = std::fs::read("registers/Groups.xml")?;
    let types = std::fs::read("registers/Types.xml")?;
    let dict = import_registers(&[&elements, &groups, &types])?;

    let mut mxf = BufReader::new(File::open("video1.mxf")?);
    let mut out = BufWriter::new(File::create("video1.xml")?);

    let options = MxfFragmentOptions {
        partition: PartitionTarget::Header,
        root_mode: RootMode::Preface,
        ..Default::default()
    };
    MxfFragmentBuilder::from_reader(&mut mxf, &mut out, &dict, options)?;
    out.flush()?;
    Ok(())
}
```

What it does:

- `import_registers` reads the three registers into one dictionary. The
  dictionary tells the converter, for each key in the file, which class,
  property or type it is.
- `MxfFragmentBuilder::from_reader` finds the header partition, reads its
  header metadata and writes the RegXML of the `Preface` and everything it
  references to `out`.
- `PartitionTarget::Header` and `RootMode::Preface` are what the command
  uses when you give no flags. The library's own defaults differ for the
  partition: `MxfFragmentOptions::default()` uses `PartitionTarget::Auto`,
  the footer partition with a fallback to the header.

## 4. Run it

```bash
cargo run
```

`video1.xml` now holds the RegXML. It is the same as the command's output,
except that the extendible enumeration values (labels such as
`TransferCharacteristic`) have no name comment after their UL: the program
did not load the Labels register. The next step adds it.

## 5. Add label names and events

Two optional parts of `MxfFragmentOptions` connect the converter to your
code:

- `auid_namer` gives a name for a UL; the converter writes it as a comment
  after the value.
- `event_handler` receives each event of the conversion (an unknown
  property, a value of the wrong length) and decides whether to go on.

Change `main.rs` to:

```rust
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};

use regxml::event::EventHandlerDecision;
use regxml::{
    AuidNamer, EventHandler, FragmentEvent, MxfFragmentBuilder, MxfFragmentOptions,
    PartitionTarget, RootMode,
};
use regxml_dict::importer::import_registers;
use regxml_dict::LabelsRegister;
use smpte_types::Auid;

/// Prints each event and goes on.
struct PrintEvents;

impl EventHandler for PrintEvents {
    fn handle(&mut self, e: &FragmentEvent) -> EventHandlerDecision {
        eprintln!("{:?} {:?}: {} ({})", e.severity, e.code, e.reason, e.location);
        EventHandlerDecision::Continue
    }
}

/// Names ULs from the Labels register.
struct Labels(LabelsRegister);

impl AuidNamer for Labels {
    fn name_of(&self, id: &Auid) -> Option<&str> {
        self.0.get(id)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let elements = std::fs::read("registers/Elements.xml")?;
    let groups = std::fs::read("registers/Groups.xml")?;
    let types = std::fs::read("registers/Types.xml")?;
    let dict = import_registers(&[&elements, &groups, &types])?;
    let labels = LabelsRegister::from_xml(&std::fs::read("registers/Labels.xml")?)?;

    let mut mxf = BufReader::new(File::open("video1.mxf")?);
    let mut out = BufWriter::new(File::create("video1.xml")?);

    let options = MxfFragmentOptions {
        partition: PartitionTarget::Header,
        root_mode: RootMode::Preface,
        event_handler: Some(Box::new(PrintEvents)),
        auid_namer: Some(Box::new(Labels(labels))),
    };
    MxfFragmentBuilder::from_reader(&mut mxf, &mut out, &dict, options)?;
    out.flush()?;
    Ok(())
}
```

`Auid` comes from the `smpte-types` crate:

```bash
cargo add smpte-types
cargo run
```

`video1.xml` now has the label comments, and is the same as the output of
`regxmllib-rs RegXMLDump -i video1.mxf`. `video1.mxf` has nothing to
report, so nothing is printed. Copy `class14.mxf` from
`../regxmllib-rs/resources/test-mxf/`, change the file name in the program,
and run it again: it prints a `VersionByteMismatch` warning.

## What you did

You converted an MXF file to RegXML from Rust: loading registers into a
dictionary, choosing the partition and root, and plugging in label names and
an event handler.

Next:

- [Embed the crates in Rust](/regxmllib-rs/v0.3.1/how-to/embed.md) covers writing to memory,
  using metadictionaries, and the lower-level crates.
- [Read the events](/regxmllib-rs/v0.3.1/how-to/events.md) shows how to stop on errors.
- [Crates](/regxmllib-rs/v0.3.1/reference/crates.md) lists the crates and links their API docs.
