> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.2/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.2/llms-full.txt.

# Generate XML Schemas

`GenerateDictionaryXMLSchema` writes XML Schemas (XSD) for RegXML made with
a set of registers, following the model mapping rules of ST 2001-1.

## Write the schemas

Make an output directory first; the command does not create it.

```bash
mkdir xsd
regxmllib-rs GenerateDictionaryXMLSchema -o xsd/
```

This uses the built-in registers. The directory then holds:

- one XSD per namespace, named after the namespace URI, for example
  `www-smpte-ra-org-reg-335-2012.xsd`;
- `reg.xsd`, the baseline schema for the `reg:` attributes and data types,
  in the namespace `http://www.smpte-ra.org/schemas/2001-1b/2013/baseline`.
  ST 2001-1 gives this namespace no fixed name (it is the SchemeURI of the
  baseline metadictionary); the name is regxmllib-rs's own;
- `st2001-1a-2013.xsd`, the metadictionary schema of ST 2001-1 Annex A,
  which `reg.xsd` includes;
- `include.xsd`, which imports all of them. Validate against this one.

With the built-in registers it also logs four `UnknownType` errors on
standard error, for strong reference types such as `EntryStrongReference`
whose target classes are not in the Groups register. The schemas are
written all the same.

## With other registers or metadictionaries

`-d` takes SMPTE registers (split by namespace) or Java's metadictionaries,
as files or directories:

```bash
regxmllib-rs GenerateDictionaryXMLSchema -d resources/regxml-dicts/ -o xsd/
```

Use the same definitions you convert with, so the schemas match the RegXML.

The single `metadict.xml` that `XMLRegistersToDict` writes does not work
here: its definitions have no namespace, and the command stops with
`… definitions have no namespace, so no target namespace for their XSD`.

Metadictionaries are checked against the metadictionary schema of
ST 2001-1. One that does not follow it gives a warning such as
`dicts/x.xml: does not conform to ST 2001-1a: line 3: …`, and is used all
the same.

## Validate RegXML

Use an XSD 1.0 validator, for example `xmllint`. The schemas import the
XLink schema from `http://www.w3.org/1999/xlink.xsd`, so the validator
needs the network, or a catalog with a local copy:

```bash
regxmllib-rs RegXMLDump -i resources/test-mxf/video1.mxf -o video1.xml
xmllint --noout --schema xsd/include.xsd video1.xml
```

```
video1.xml validates
```

Not every file validates, and that is usually the file: the RegXML of
`resources/test-mxf/indirect.mxf` does not, because its
`TaggedValueDefinition` objects lack `TaggedValueParentProperties`, which
the Groups register marks as required.

## How the schemas differ from Java's

The command writes the same set of files as Java's
`GenerateDictionaryXMLSchema`, with a few differences listed in
[Differences from Java regxmllib](/regxmllib-rs/v0.3.2/explanation/java-differences.md#xml-schemas).
