> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.2/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.2/llms-full.txt.

# CLI

All commands are subcommands of one binary, `regxmllib-rs`. The help texts
below are the output of `--help`, generated from the binary when the site
is built.


````
Prepend `regxmllib-rs` to any existing Java regxmllib invocation:

  java -cp regxmllib.jar RegXMLDump -all -header -d dicts/ -i file.mxf
  regxmllib-rs RegXMLDump -all -header -d dicts/ -i file.mxf

Usage: regxmllib-rs <COMMAND>

Commands:
  RegXMLDump                   Export MXF header metadata as RegXML (SMPTE ST 2001-1) [aliases: regxml-dump, regxml_dump, dump]
  XMLRegistersToDict           Convert SMPTE register XMLs into a compiled metadictionary XML [aliases: xml-registers-to-dict, xml_registers_to_dict]
  GenerateDictionaryXMLSchema  Generate XML Schemas (one per namespace, reg.xsd, st2001-1a-2013.xsd, include.xsd) from RegXML metadictionaries [aliases: gen-dict-xsd, gen_dict_xsd]
  help                         Print this message or the help of the given subcommand(s)

Options:
  -h, --help
          Print help (see a summary with '-h')
````


## Flags in Java style

Flags of more than one letter can be written with one dash, as Java
regxmllib takes them (`-all`, `-header`, `-ed`), or with two
(`--all`, `--header`, `--ed`). One-letter flags (`-i`, `-d`) take one dash.

Each subcommand also has lower-case aliases, shown in the list above:
`regxml-dump` or `dump` for `RegXMLDump`, and so on.

## RegXMLDump

Writes the RegXML of the header metadata of an MXF file.


````
Export MXF header metadata as RegXML (SMPTE ST 2001-1)

Usage: regxmllib-rs RegXMLDump [OPTIONS] --input <FILE>

Options:
  -d, --dict <PATH>...    Dictionary directory or register XML files (default: embedded SMPTE registers)
  -l, --labels <PATH>...  Labels register XML file(s) for ExtendibleEnumeration symbol resolution
  -i, --input <FILE>      Input MXF file
  -o, --output <FILE>     Output file (stdout if omitted)
      --header            Use the header partition (default, as in Java RegXMLDump)
      --footer            Use the footer partition
      --auto              Use footer if available, fall back to header
      --all               Dump all header metadata, the full Preface tree (default, as in Java RegXMLDump)
      --ed                Dump only the first EssenceDescriptor
  -h, --help              Print help
````


| Flag | Default | Notes |
| - | - | - |
| `-d` | built-in registers | SMPTE registers (Elements, Groups, Types) or Java metadictionaries, as files or directories (all `*.xml` inside). One kind per call. |
| `-l` | built-in Labels register | Names for the values of extendible enumerations, written in a comment after the UL. Several files are merged. |
| `-i` | (required) | The MXF file. |
| `-o` | standard output | The RegXML file. |
| `-header` / `-footer` / `-auto` | `-header` | The partition to read. `-auto` reads the footer if it has header metadata, else the header. |
| `-all` / `-ed` | `-all` | The whole `Preface` tree, or only the first essence descriptor. |

Events of the conversion go to standard error; `RUST_LOG` sets the level
(default `info`). See [Read the events](/regxmllib-rs/v0.3.2/how-to/events.md).

Exit status: 0 on success, 1 on an error (unreadable file, no header
metadata in the chosen partition, a fatal event), 2 on wrong flags.

## XMLRegistersToDict

Converts SMPTE register files into one metadictionary.


````
Convert SMPTE register XMLs into a compiled metadictionary XML

Usage: regxmllib-rs XMLRegistersToDict [OPTIONS] <OUTPUT>

Arguments:
  <OUTPUT>  Output directory or file (directory → writes metadict.xml inside it)

Options:
  -e, --elements <FILE>  Elements register XML file
  -g, --groups <FILE>    Groups register XML file
  -t, --types <FILE>     Types register XML file
  -l, --labels <FILE>    Labels register XML file
  -h, --help             Print help
````


At least one of `-e`, `-g`, `-t`, `-l` is needed. If `OUTPUT` is an existing
directory, the file is `OUTPUT/metadict.xml`; otherwise `OUTPUT` is the file
name. The command prints the number of definitions and the size written on
standard error.

Java writes one metadictionary per namespace; this command writes one file
whose definitions have no namespace. `RegXMLDump` and
`GenerateDictionaryXMLSchema` read the registers directly, so they do not
need it.

## GenerateDictionaryXMLSchema

Writes XML Schemas for RegXML.


````
Generate XML Schemas (one per namespace, reg.xsd, st2001-1a-2013.xsd, include.xsd) from RegXML metadictionaries

Usage: regxmllib-rs GenerateDictionaryXMLSchema [OPTIONS] --output <DIR>

Options:
  -d, --dict <PATH>...  Metadictionary files or SMPTE registers, or directories of them (default: the embedded SMPTE registers)
  -o, --output <DIR>    Output directory: one XSD per namespace, reg.xsd, st2001-1a-2013.xsd and include.xsd
  -h, --help            Print help
````


| Flag | Default | Notes |
| - | - | - |
| `-d` | built-in registers | Metadictionaries, or SMPTE registers (split by namespace), as files or directories. |
| `-o` | (required) | An existing directory. |

Writes one XSD per namespace (named after the namespace URI), `reg.xsd`,
`st2001-1a-2013.xsd` and `include.xsd`. See [Generate XML Schemas](/regxmllib-rs/v0.3.2/how-to/generate-xsd.md).
