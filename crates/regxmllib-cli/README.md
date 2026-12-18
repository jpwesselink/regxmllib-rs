# regxmllib-cli

The `regxmllib-rs` command: converts MXF header metadata to RegXML
(SMPTE ST 2001-1), SMPTE registers to metadictionaries, and metadictionaries
to XML Schemas. It takes the same commands and flags as Java regxmllib, so an
existing invocation works with `regxmllib-rs` in front of it:

```sh
regxmllib-rs RegXMLDump -all -header -i video.mxf
regxmllib-rs XMLRegistersToDict -e Elements.xml -g Groups.xml -t Types.xml -l Labels.xml outdir/
regxmllib-rs GenerateDictionaryXMLSchema -o outdir/
```

The SMPTE Elements, Groups, Types and Labels registers are built in, so `-d`
and `-l` are optional. The root
[README](https://github.com/jpwesselink/regxmllib-rs#cli) lists every flag and
where the output differs from Java's.

Install with `cargo install regxmllib-cli`. The library part of this crate has
one function per command, for use from Rust.

This crate is part of [regxmllib-rs](https://github.com/jpwesselink/regxmllib-rs),
a Rust port of [sandflow/regxmllib](https://github.com/sandflow/regxmllib) by
Pierre-Anthony Lemieux. API documentation is on
[docs.rs](https://docs.rs/regxmllib-cli).

## Example

```rust,no_run
use std::path::Path;
use regxml::{PartitionTarget, RootMode};
use regxmllib_cli::run_regxml_dump;

fn main() -> anyhow::Result<()> {
    // As `regxmllib-rs RegXMLDump -all -header -i video.mxf -o video.xml`,
    // with the built-in registers.
    run_regxml_dump(
        &[],
        &[],
        Path::new("video.mxf"),
        Some(Path::new("video.xml")),
        PartitionTarget::Header,
        RootMode::Preface,
    )
}
```

## Licence

MIT. Third-party material and its licences are listed in
[THIRD-PARTY-NOTICES](https://github.com/jpwesselink/regxmllib-rs/blob/main/THIRD-PARTY-NOTICES).
The built-in registers are the SMPTE Metadata Registers
(<https://registry.smpte-ra.org>).
