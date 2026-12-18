> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.2/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.2/llms-full.txt.

# Crates

regxmllib-rs is six crates, each published on crates.io with API docs on
docs.rs. Each depends only on the ones above it in this list.

| Crate | Standards | What it does | Docs |
| - | - | - | - |
| `smpte-types` | ST 298, ST 330 | `Ul`, `Auid`, `Idau`, `Uuid`, `Umid`, `HalfFloat`: the identifiers and small types the other crates use. | [docs.rs](https://docs.rs/smpte-types) |
| `smpte-klv` | ST 336 | KLV triplets, BER lengths, local sets and their tags (`KlvStream`, `LocalSet`, `LocalTagRegister`). | [docs.rs](https://docs.rs/smpte-klv) |
| `smpte-mxf` | ST 377-1 | Partition packs, primer packs, the Random Index Pack, fill items, and seeking to the header or footer partition. | [docs.rs](https://docs.rs/smpte-mxf) |
| `regxml-dict` | ST 335, ST 395, ST 2001-1 | Reads SMPTE register XML and metadictionaries into definitions (`MetaDictionary`, `MetaDictionaryCollection`, `LabelsRegister`) and resolves them (`DefinitionResolver`). | [docs.rs](https://docs.rs/regxml-dict) |
| `regxml` | ST 2001-1 | The conversion: `FragmentBuilder` (one object and what it references), `MxfFragmentBuilder` (a whole MXF file), `XmlSchemaBuilder` (XSD), events. | [docs.rs](https://docs.rs/regxml) |
| `regxmllib-cli` | | The `regxmllib-rs` binary, with the SMPTE registers built in. | [docs.rs](https://docs.rs/regxmllib-cli) |

```
smpte-types → smpte-klv → smpte-mxf → regxml-dict → regxml → regxmllib-cli
```

All crates have the same version and are released together. The minimum
Rust version is 1.86.

## Which to add

- To convert MXF files to RegXML: `regxml` and `regxml-dict`, plus the
  register files. See [Embed the crates in Rust](/regxmllib-rs/v0.3.2/how-to/embed.md).
- To read MXF partitions or KLV without RegXML: `smpte-mxf` and
  `smpte-klv`.
- To parse or print ULs, UUIDs and UMIDs: `smpte-types`.

`regxmllib-cli` holds the command. Its library functions
(`run_regxml_dump`, `run_xml_registers_to_dict`, `run_gen_dict_xsd`) are
what the subcommands call, with the built-in registers.

## Licence

The crates are MIT-licensed. They are a port of sandflow/regxmllib
(BSD-2-Clause, by Pierre-Anthony Lemieux); each crate ships a
`THIRD-PARTY-NOTICES` file with that licence. The `regxml` crate includes
the baseline schema `reg.xsd`, written for regxmllib-rs from ST 2001-1;
`regxml-dict` includes the metadictionary schemas of ST 2001-1 (document
elements ST 2001-1a and ST 2001-1b, BSD-3-Clause, by SMPTE); and
`regxmllib-cli` the SMPTE
registers.
