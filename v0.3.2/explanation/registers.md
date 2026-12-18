> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.2/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.2/llms-full.txt.

# Built-in registers

The `regxmllib-rs` binary contains four SMPTE Metadata Registers, compiled
in from `crates/regxmllib-cli/registers/`:

| Register | Defines | Used for |
| - | - | - |
| `Elements.xml` | Properties (and other elements) | Property names and types |
| `Groups.xml` | Classes (groups) and their members | Object names, which properties belong to which class |
| `Types.xml` | Data types | How each value is decoded and written |
| `Labels.xml` | Labels | Names in comments after extendible enumeration values |

They come from [registry.smpte-ra.org](https://registry.smpte-ra.org). Each
file's header marks it as a draft register. The repository keeps identical
copies in `resources/registers/` for the tests.

## Why built in

Java regxmllib needs register files, compiled into metadictionaries, on
every run. With the registers in the binary, `regxmllib-rs RegXMLDump -i
file.mxf` works with nothing else installed, and the output does not depend
on which register files happen to be on the machine.

## What it means for the output

The registers decide the names, namespaces and types in the RegXML. A
property that is not in the built-in registers becomes an "Unknown property"
comment with an `UnknownProperty` event. A newer register version can add
names or move entries, so the same file can give different RegXML with
another register version.

The built-in registers change only with a release of regxmllib-rs. To use
another version, pass it with `-d` (and `-l` for labels); see
[Use your own registers](/regxmllib-rs/v0.3.2/how-to/own-registers.md).

The library crates do not contain the registers. A Rust program that uses
`regxml` loads them itself; see [Embed the crates in Rust](/regxmllib-rs/v0.3.2/how-to/embed.md).

## Namespaces

Entries in the registers carry a namespace. When the built-in registers are
split by namespace (as `GenerateDictionaryXMLSchema` does), they give 29
namespaces, the same set as the metadictionaries of Java regxmllib's tests
in `resources/regxml-dicts/`. The main ones are:

- `http://www.smpte-ra.org/reg/335/2012`: elements (properties);
- `http://www.smpte-ra.org/reg/395/2014/13/1/aaf`: groups of the AAF/MXF
  object model (`Preface`, `SourcePackage`, descriptors);
- `http://www.smpte-ra.org/reg/2003/2012`: types.

## Licence

The register files carry no copyright or licence text. They are listed in
`THIRD-PARTY-NOTICES` with their source.
