# regxml

Turns MXF header metadata into RegXML (SMPTE ST 2001-1), and makes the XML
Schemas that RegXML is validated against.

- `MxfFragmentBuilder` reads an MXF file, finds the header metadata of the
  header or footer partition, and writes the Preface (or the essence
  descriptor) and everything it strongly references as one RegXML fragment
  (ST 2001-1 §7.2).
- `FragmentBuilder` does the conversion of one set and what it references,
  following the data mapping rules of ST 2001-1 §8: Rule 3 (objects), Rule 4
  (properties) and Rule 5 (property values, Rules 5.1 to 5.15).
- `XmlSchemaBuilder` makes one XSD per metadictionary with the model mapping
  rules of ST 2001-1 §9; `BASELINE_SCHEMA` is the baseline schema `reg.xsd`
  (Rules 1 and 2, written from the schema fragments of the standard), which
  includes the metadictionary schema `METADICT_SCHEMA`, and `include_schema`
  writes the `include.xsd` that imports them all.

What the conversion runs into (an unknown set or property, a value of the
wrong length, a missing strong reference target) is reported to an
`EventHandler` with the event codes and severities of Java regxmllib.

Rule and clause numbers are those of ST 2001-1:2013; the 2015 revision numbers
them the same way.

This crate is part of [regxmllib-rs](https://github.com/jpwesselink/regxmllib-rs),
a Rust port of [sandflow/regxmllib](https://github.com/sandflow/regxmllib) by
Pierre-Anthony Lemieux. API documentation is on
[docs.rs](https://docs.rs/regxml). The `regxmllib-cli` crate has the
command-line tool, with the SMPTE registers built in.

## Example

Convert the header metadata of an MXF file, with definitions from the SMPTE
registers:

```rust,no_run
use std::fs::{self, File};
use std::io::BufReader;
use regxml::{MxfFragmentBuilder, MxfFragmentOptions};
use regxml_dict::importer::import_registers;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let elements = fs::read("registers/Elements.xml")?;
    let groups = fs::read("registers/Groups.xml")?;
    let types = fs::read("registers/Types.xml")?;
    let dict = import_registers(&[&elements, &groups, &types])?;

    let mut mxf = BufReader::new(File::open("video.mxf")?);
    let mut out = Vec::new();
    MxfFragmentBuilder::from_reader(&mut mxf, &mut out, &dict, MxfFragmentOptions::default())?;
    println!("{}", String::from_utf8(out)?);
    Ok(())
}
```

`MxfFragmentOptions::default()` reads the footer partition if it has header
metadata and the header partition otherwise, starts from the Preface, and
drops events.

## Licence

MIT. Third-party material and its licences are listed in
[THIRD-PARTY-NOTICES](https://github.com/jpwesselink/regxmllib-rs/blob/main/THIRD-PARTY-NOTICES).
