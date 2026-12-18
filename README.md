# regxmllib-rs

A Rust port of [sandflow/regxmllib](https://github.com/sandflow/regxmllib) by Pierre-Anthony Lemieux, the Java reference implementation of SMPTE ST 2001-1 RegXML. regxmllib is licensed under BSD-2-Clause; see [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES) for its licence and for the files in this repository that come from it.

**Documentation:** https://jpwesselink.github.io/regxmllib-rs/ (guides, CLI reference, events). API docs are on [docs.rs](https://docs.rs/regxml).

Converts MXF (Material Exchange Format) header metadata into RegXML, an XML representation defined by SMPTE ST 2001-1. The test suite compares the output with the Java tool's output for the test files in `resources/`.

## Why

- **No JVM required.** A single native binary. The SMPTE registers are built in, so it runs without any other files. The Linux binaries link dynamically against glibc.
- **Embeddable.** Each layer is a standalone library crate usable independently.
- **npm-packageable.** Prebuilt binaries can be distributed via npm for use in JS/TS toolchains (`npx regxmllib-rs dump ...`).

## Scope

| Standard | Coverage |
|---|---|
| SMPTE ST 2001-1 | RegXML fragment builder, XSD schema generator |
| SMPTE ST 377-1 | MXF partition packs, primer packs, RIP, header/footer seeking |
| SMPTE ST 336 | KLV triplets, BER length decoding, local sets |
| SMPTE ST 335 / ST 395 | Register XML import, metadictionary, definition resolution |

## Crates

```
smpte-types      UL, AUID, UUID, UMID, HalfFloat
smpte-klv        KLV stream, BER decoder, local sets
smpte-mxf        Partition/primer/RIP parsing, file seeking
regxml-dict      SMPTE register XML import, metadictionary, definition resolver
regxml           FragmentBuilder (ST 2001-1 Rules 3–5), MxfFragmentBuilder, XmlSchemaBuilder
regxmllib-cli    regxml-dump, xml-registers-to-dict, gen-dict-xsd
```

Dependency order: `smpte-types` → `smpte-klv` → `smpte-mxf` → `regxml-dict` → `regxml` → `regxmllib-cli`

## Drop-in replacement for Java regxmllib

Existing Java invocations work unchanged — just prepend `regxmllib-rs` (or `npx regxmllib-rs`):

```bash
# Java
java -cp regxmllib.jar RegXMLDump -all -header -d dicts/ -i file.mxf

# Rust — identical flags, no JVM
regxmllib-rs RegXMLDump -all -header -d dicts/ -i file.mxf
npx regxmllib-rs RegXMLDump -all -header -d dicts/ -i file.mxf
```

| Task | Java (`sandflow/regxmllib`) | Rust (`regxmllib-rs`) |
|---|---|---|
| Dump MXF as RegXML | `RegXMLDump -all -header -d <dicts/> -i file.mxf` | `regxmllib-rs RegXMLDump -all -header -d <dicts/> -i file.mxf` |
| Dump only EssenceDescriptor | `RegXMLDump -ed -auto -d <dicts/> -i file.mxf` | `regxmllib-rs RegXMLDump -ed -auto -d <dicts/> -i file.mxf` |
| Convert registers to metadictionary | `XMLRegistersToDict -e Elements.xml -l Labels.xml -g Groups.xml -t Types.xml <outdir/>` | `regxmllib-rs XMLRegistersToDict -e Elements.xml -l Labels.xml -g Groups.xml -t Types.xml <outdir/>` |
| Generate XSD from metadictionary | `GenerateDictionaryXMLSchema -d dict1 dict2 -o <outdir/>` | `regxmllib-rs GenerateDictionaryXMLSchema -d dict1 dict2 -o <outdir/>` |

Notable differences:

- **Registers built in.** The SMPTE Elements, Groups, Types and Labels registers are compiled into the binary, so `-d` and `-l` are optional. Pass them to use other registers.
- **No pre-compilation step.** `RegXMLDump` reads raw SMPTE register XMLs directly. The Java tool requires pre-compiled metadictionary files from `XMLRegistersToDict` first.
- **Single output file.** `XMLRegistersToDict` writes one combined `metadict.xml` instead of one file per namespace.
- **Schemas from registers.** `GenerateDictionaryXMLSchema` also takes SMPTE registers (or none, for the built-in ones) and splits them by namespace, so it writes the same set of files as from Java's metadictionaries.
- **No `GenerateXMLSchemaDocuments`.** The Java tool writes the XSD of the metadictionary format from its JAXB classes; it is not ported.
- **`-d` accepts directories.** Pass a directory and all `*.xml` files inside are used automatically.

## CLI

All commands are subcommands of the single `regxmllib-rs` binary.

### RegXMLDump — Export MXF header metadata as RegXML

```bash
regxmllib-rs RegXMLDump -all -header -i video.mxf

# with registers from disk instead of the built-in ones
regxmllib-rs RegXMLDump \
  -all -header \
  -d resources/registers/ \
  -i video.mxf
```

Options:
- `-d` — a directory or files of SMPTE registers (Elements.xml, Groups.xml, Types.xml), or of metadictionaries as Java's `XMLRegistersToDict` writes them; optional, defaults to the built-in registers
- `-l` — SMPTE Labels register XML; the name of each ExtendibleEnumeration value goes in a comment after its UL, as in the Java tool. Optional, defaults to the built-in Labels register
- `-i` — input MXF file
- `-o` — output file (default: stdout)
- `-header` / `-footer` / `-auto` — partition selection (default `-header`, as in Java)
- `-all` / `-ed` — full Preface tree or EssenceDescriptor only (default `-all`, as in Java)

What the conversion runs into (an unknown group or property, a value of the wrong length, a missing strong reference target, …) is logged to stderr with Java's event codes and severities, from INFO up (`RUST_LOG` overrides). Where Java keeps a note in the output, the RegXML has the same comment.

### XMLRegistersToDict — Convert SMPTE registers to metadictionary

```bash
regxmllib-rs XMLRegistersToDict \
  -e resources/registers/Elements.xml \
  -g resources/registers/Groups.xml \
  -t resources/registers/Types.xml \
  -l resources/registers/Labels.xml \
  outdir/
```

Writes `metadict.xml` into the output directory.

The file does not yet follow the metadictionary schema of ST 2001-1 (document element ST 2001-1a): its SchemeID and SchemeURI are empty, because it holds the definitions of every namespace, and it has the 6-byte integer type `UInt48`, which the schema does not allow.

### GenerateDictionaryXMLSchema — Generate XML Schemas from metadictionaries

```bash
regxmllib-rs GenerateDictionaryXMLSchema \
  -d dicts/ \
  -o outdir/
```

Writes into the output directory, as the Java tool does:

- one XSD per metadictionary (namespace), named after the namespace URI, e.g. `www-smpte-ra-org-reg-335-2012.xsd`, made with the model mapping rules of ST 2001-1 (Rules 4–6);
- `reg.xsd`, the baseline schema (Rules 1–2), in the baseline namespace this crate's RegXML uses, `http://www.smpte-ra.org/schemas/2001-1b/2013/baseline`. It is written from the schema fragments of ST 2001-1 clause 9, not taken from Java; a comment at its top lists where it departs from them. ST 2001-1 gives the baseline namespace no fixed name (it is the SchemeURI of the baseline metadictionary), so this name is regxmllib-rs's own;
- `st2001-1a-2013.xsd`, the metadictionary schema of ST 2001-1 Annex A as SMPTE publishes it, which `reg.xsd` includes (Rule 1);
- `include.xsd`, which imports all of them. Validate RegXML against this one.

`-d` takes metadictionaries, or SMPTE registers, which are split by namespace; without `-d` the built-in registers are used. The output directory must exist.

Metadictionaries given with `-d`, here and to `RegXMLDump`, are checked against the metadictionary schema of ST 2001-1 (document elements ST 2001-1a and ST 2001-1b). A violation is logged as a warning and the metadictionary is used all the same.

The schemas differ from Java's in a few places:

- Rule 6.5 (Indirect) has mixed content and `processContents="skip"`, as ST 2001-1 gives it. Java leaves both out, so its schema rejects an Indirect value that is text.
- `reg:uid` is required of a class only if its unique identifier property is required. If that property is optional, `reg:uid` is optional too, because an object without the property has no value for it.
- Integer types of a size other than 1, 2, 4 or 8 bytes (`UInt48` in the current registers) get a range check. Java does not know these types.
- `PackageIDType` and `HexByteArrayType` in `reg.xsd` have no leading space in their patterns, which ST 2001-1 prints and Java keeps for `PackageIDType`.
- `reg.xsd` includes the metadictionary schema, as Rule 1 asks, so an extension metadictionary can be written as `reg:Extension`. Java's leaves the include out.
- Definitions are written in order of symbol, so the output does not depend on hash order. There is no `Created:` date comment.

Against these schemas, 6 of the 8 golden RegXML files in `resources/test-regxml/` are valid. The other two are invalid because of their content:

- `escape-chars.xml` uses `reg:escape`, which Java's FragmentBuilder writes. ST 2001-1 names the attribute `reg:escaped`.
- `indirect.xml` has TaggedValueDefinition objects without `TaggedValueParentProperties`, which the Groups register marks as required.

## Development

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

### Golden-file tests

The integration test suite (`crates/regxmllib-cli/tests/mxf_to_regxml.rs`) converts 8 MXF files and compares the output with the Java reference RegXML: elements, attributes, text and comments. Namespace prefixes may differ. A second test converts them with the Labels register and checks that only the label comments are added.

```bash
cargo test -p regxmllib-cli --test mxf_to_regxml
```

## Resources

```
resources/
  registers/        SMPTE Elements, Groups, Types, Labels register XMLs
  regxml-dicts/     Precompiled metadictionary XMLs (three baseline namespaces)
  test-mxf/         9 MXF files used by the test suite
  test-regxml/      Java reference RegXML golden files (8 files)
```

The metadictionaries, test MXF files and golden files come from sandflow/regxmllib. The registers are the SMPTE Metadata Registers (https://registry.smpte-ra.org). See [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES).

## Releasing to npm

### Via GitHub Actions (all platforms)

1. Bump the version across all packages:
   ```bash
   cd npm && pnpm -r version 0.2.0
   ```

2. Commit and push the version bump.

3. Go to **Actions → Publish npm packages → Run workflow**.
   - Leave **dry_run** checked to pack without publishing.
   - Uncheck **dry_run** to publish to npmjs.com (requires `NPM_TOKEN` secret).

The workflow builds binaries for all 6 platforms in parallel, stages them, and publishes each platform package followed by the launcher.

### Locally (current platform only)

Requires Node ≥ 22.12 and pnpm.

```bash
cd npm

# dry run — build + pack, nothing published
node ./scripts/local-publish.ts

# publish current platform package + launcher
node ./scripts/local-publish.ts --publish
```

Scripts are `.ts` — Node ≥ 22.12 runs them directly without any transpilation step.

This builds the Rust binary for the host platform, stages it into the correct package, and publishes only that platform package plus the `regxmllib-rs` launcher.

> When publishing locally you only release the binary for your current machine. Use the GitHub Actions workflow to release all platforms simultaneously.

## Related

- [sandflow/regxmllib](https://github.com/sandflow/regxmllib) — the Java reference implementation this project ports
- [SMPTE ST 2001-1](https://www.smpte.org/) — RegXML specification
- [SMPTE ST 377-1](https://www.smpte.org/) — MXF specification

## Licence

MIT, see [LICENSE](LICENSE). Third-party material and its licences are listed in [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES).
