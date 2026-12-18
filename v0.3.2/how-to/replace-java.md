> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.2/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.2/llms-full.txt.

# Replace a Java regxmllib call

The three tools of [sandflow/regxmllib](https://github.com/sandflow/regxmllib)
are subcommands of `regxmllib-rs`, with the same names and flags. Replace
the Java part of the command line with `regxmllib-rs` (or
`npx regxmllib-rs`) and keep the rest.

## RegXMLDump

```bash
# Java
java -cp regxmllib.jar RegXMLDump -all -header -d dicts/ -i file.mxf

# regxmllib-rs
regxmllib-rs RegXMLDump -all -header -d dicts/ -i file.mxf
```

`-d` takes the metadictionaries that Java's `XMLRegistersToDict` wrote, as
before. For example, with the metadictionaries in the repository:

```bash
regxmllib-rs RegXMLDump -all -header -d resources/regxml-dicts/ -i resources/test-mxf/video1.mxf
```

You can also drop `-d`: the SMPTE registers are built in, and give the same
output for this file. Drop `-all -header` too if you like; they are the
defaults, as in Java.

Write to a file with `-o out.xml` instead of redirecting standard output;
redirecting works too.

## XMLRegistersToDict

```bash
# Java
java -cp regxmllib.jar XMLRegistersToDict -e Elements.xml -l Labels.xml -g Groups.xml -t Types.xml dicts/

# regxmllib-rs
regxmllib-rs XMLRegistersToDict -e Elements.xml -l Labels.xml -g Groups.xml -t Types.xml dicts/
```

regxmllib-rs writes one file, `dicts/metadict.xml`, where Java writes one
file per namespace. You do not need this step for `RegXMLDump` or
`GenerateDictionaryXMLSchema`: both read the registers directly.

The `metadict.xml` it writes has no namespace (its `SchemeURI` is empty),
so `RegXMLDump -d dicts/metadict.xml` gives RegXML without the register
namespaces, and `GenerateDictionaryXMLSchema` refuses it. Pass the registers
themselves to those commands.

## GenerateDictionaryXMLSchema

```bash
# Java
java -cp regxmllib.jar GenerateDictionaryXMLSchema -d dicts/*.xml -o xsd/

# regxmllib-rs
regxmllib-rs GenerateDictionaryXMLSchema -d dicts/*.xml -o xsd/
```

The output directory must exist. See [Generate XML Schemas](/regxmllib-rs/v0.3.2/how-to/generate-xsd.md).

## What is different

- **`-d` is optional.** Without it the built-in SMPTE registers are used.
  `-d` takes Java's metadictionaries or the SMPTE register files, and a
  directory stands for all `*.xml` files in it. Do not mix the two kinds in
  one call.
- **`-l` is optional.** The built-in Labels register names the values of
  extendible enumerations in comments, as `-l Labels.xml` does in Java.
- **Events go to standard error** with Java's codes and severities. See
  [Read the events](/regxmllib-rs/v0.3.2/how-to/events.md).
- **`GenerateXMLSchemaDocuments` is not there.** It writes the XSD of
  Java's metadictionary format from its JAXB classes and is not ported.
- **The output is not byte for byte the same.** Namespace prefixes differ,
  Java's header comments (`Created`, `From`, `Partition`, `By`) are not
  written, and in a few places regxmllib-rs follows ST 2001-1 where Java
  does not. See [Differences from Java regxmllib](/regxmllib-rs/v0.3.2/explanation/java-differences.md).

Long flags work with two dashes too (`--all`, `--header`), and each
subcommand has lower-case aliases: `regxml-dump` (or `dump`),
`xml-registers-to-dict`, `gen-dict-xsd`. See [CLI](/regxmllib-rs/v0.3.2/reference/cli.md).
