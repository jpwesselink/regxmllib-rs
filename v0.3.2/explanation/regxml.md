> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.2/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.2/llms-full.txt.

# What RegXML is

An MXF file (SMPTE ST 377-1) starts with header metadata: a set of objects
that describe the file. There is a `Preface`, packages for the material and
its source, tracks with sequences of clips, and descriptors that say what
the essence is (picture size, sample rate, compression). The objects are
stored as KLV local sets (SMPTE ST 336): binary keys, lengths and values,
with two-byte tags that a primer pack maps to full 16-byte keys.

None of that is readable without knowing what each key means. The meaning is
in the SMPTE Metadata Registers: the Groups register defines the classes,
the Elements register the properties, the Types register the data types,
and the Labels register the labels used as values.

RegXML, defined by SMPTE ST 2001-1, is the XML form of this data. Its data
mapping rules say how each object, property and value becomes XML:

- an object becomes an element named after its class
  (`<SourcePackage>`);
- a property becomes a child element named after the property
  (`<PackageID>`);
- a value is written according to its type: integers as numbers, ULs and
  UUIDs as URNs, enumerations by name, records such as `Rational` as text
  (`24000/1001`), strong references as the nested object.

Names are qualified by the namespace of the register entry they come from,
for example `http://www.smpte-ra.org/reg/335/2012` for properties of the
2012 Elements register. ST 2001-1 also has model mapping rules, which turn
the definitions into an XML Schema that RegXML can be validated against.

The result is the same metadata in a form that ordinary XML tools can read,
compare, search and validate, without an MXF parser.

## Fragments and documents

ST 2001-1 describes whole RegXML documents and fragments of them. Like Java
regxmllib, regxmllib-rs writes fragments: one root object (the `Preface`,
or an essence descriptor with `-ed`) and everything it references. See
[ST 2001-1 rules](/regxmllib-rs/v0.3.2/reference/rules.md) for the rules it applies.

## Metadictionaries

ST 2001-1 describes definitions in metadictionaries: XML files with the
classes, properties and types of one namespace. Java regxmllib's
`XMLRegistersToDict` makes them from the SMPTE registers, and its
`RegXMLDump` reads them. regxmllib-rs reads the registers directly, or
metadictionaries when you give them. See
[Use your own registers](/regxmllib-rs/v0.3.2/how-to/own-registers.md).

## Further reading

- [sandflow/regxmllib](https://github.com/sandflow/regxmllib), the Java
  reference implementation by Pierre-Anthony Lemieux.
- SMPTE ST 2001-1, XML Representation of SMPTE Registered Data (RegXML).
- SMPTE ST 377-1, MXF File Format Specification.
- The SMPTE Metadata Registers at
  [registry.smpte-ra.org](https://registry.smpte-ra.org).
