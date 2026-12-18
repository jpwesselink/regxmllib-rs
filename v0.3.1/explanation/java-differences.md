> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.1/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.1/llms-full.txt.

# Differences from Java regxmllib

regxmllib-rs is a port of [sandflow/regxmllib](https://github.com/sandflow/regxmllib)
by Pierre-Anthony Lemieux. Its test suite converts the MXF files in
`resources/test-mxf/` and compares the result with the RegXML Java
regxmllib wrote for them: elements, attributes, text and comments.

The aim is the same output as Java. Where Java and the text of SMPTE ST
2001-1 or ST 377-1 disagree, regxmllib-rs follows the standard. This page
lists those places, and the other differences.

## Where regxmllib-rs follows the standard

**`reg:escaped`, not `reg:escape`.** Text with characters XML cannot hold
is escaped as `$#x…;`, and the element is marked. Java marks it with
`reg:escape="true"`. ST 2001-1 (2013 and 2015, rules 5.1 and 5.12) and the
baseline schema `reg.xsd` name the attribute `reg:escaped`, and
regxmllib-rs writes that. The `escape-chars.xml` reference file in the
repository was changed to match, and now validates against the schema.

**UL or UUID in an IDAU.** An IDAU holds either a UL or a UUID with its
halves swapped. It is a UL when bit 7 of byte 9 is clear: that byte is the
first byte of the UL's second half, or of the UUID's first half, where it
says which. Java's `IDAU.isUL` tests byte 10, which in a UUID can be
anything.

**Run-in and footer offsets.** An MXF file may start with a run-in before
the header partition. The `FooterPartition` offset in the header partition
pack, and the offsets in the Random Index Pack, count from the first byte of
the header partition pack key (ST 377-1:2019, 6.3, Table 30), so the run-in
length has to be added to both. Java adds it to `FooterPartition` only.

**Boolean.** A Boolean is true for any value but 0 (ST 377-1). Java has a
check for this, but it compares the element type (`UInt8`) with `Boolean`
and so never applies.

## Where regxmllib-rs does more

- **`-auto` falls back to the header.** It reads the footer partition if it
  has header metadata, and the header partition otherwise. In Java the
  retry does not happen.
- **Opaque, Stream and LensSerialFloat values** are written as hexadecimal.
  Java stops with an error.
- **Reading is bounded.** It stops at the end of the header metadata
  (`HeaderByteCount`) or at the first essence, index or partition key, and
  refuses values over 256 MiB.
- **Strong references.** An object reached by a second strong reference
  stops the conversion with an error, instead of being written again; a
  file crafted that way could otherwise grow to gigabytes of XML. A cycle
  is cut with a `CircularStrongReference` event, as in Java.
- **Version bytes.** Keys are matched to register entries regardless of
  the version byte, with a `VersionByteMismatch` warning.

## Where the output differs

- **Baseline namespace.** The `reg:` prefix is bound to
  `http://www.smpte-ra.org/schemas/2001-1b/2013/baseline`. Java uses a
  namespace under its own domain. The reference files in the repository use
  the regxmllib-rs namespace.
- **Namespace prefixes** differ (`ns1`, `ns2` where Java writes `r0`,
  `r1`). Prefixes carry no meaning in XML.
- **No header comments.** Java starts its output with comments (`Created`,
  `From`, `Partition`, `By`); regxmllib-rs writes none.
- **Weak references.** Java renders the stored bytes as the unique
  identifier type of the target class; regxmllib-rs looks up the target
  object in the file and writes its unique identifier. On the test files
  the result is the same.

## The command line

- **Registers built in.** The SMPTE Elements, Groups, Types and Labels
  registers are in the binary, so `-d` and `-l` are optional.
- **No compile step.** `RegXMLDump` and `GenerateDictionaryXMLSchema` read
  the SMPTE registers directly; Java needs metadictionaries from
  `XMLRegistersToDict` first. Java's metadictionaries still work with `-d`.
- **One output file.** `XMLRegistersToDict` writes one `metadict.xml`
  instead of one file per namespace.
- **No `GenerateXMLSchemaDocuments`.** It writes the XSD of Java's
  metadictionary format from its JAXB classes, and is not ported.
- **Extras:** `-o` for the output file, several `-l` files, lower-case
  aliases for the subcommands, and events logged to standard error.

## XML Schemas

`GenerateDictionaryXMLSchema` writes the same set of files as Java's. The
schemas differ in a few places:

- **Indirect** (rule 6.5) has mixed content and `processContents="skip"`, as
  ST 2001-1 gives it. Java leaves both out, so its schema rejects an
  Indirect value that is text.
- **`reg:uid`** is required on a class only if its unique identifier
  property is required. If the property is optional, so is `reg:uid`,
  because an object without the property has no value for it.
- **Integer types of other sizes** than 1, 2, 4 or 8 bytes (`UInt48` in the
  current registers) get a range check. Java does not know these types.
- **`PackageIDType`** in `reg.xsd` has no leading space in its pattern.
- **Order.** Definitions are written in order of symbol, so the output does
  not depend on hash order, and there is no `Created:` date comment.

## Known gaps

Places where regxmllib-rs does not follow ST 2001-1 yet:

- Extendible enumeration values are written as a UL with the name in a
  comment, where rule 5.3 asks for the name. Java does the same, and the schemas
  (rule 6.3) accept any AUID to match.
- Opaque values lack `reg:actualType` and `reg:byteOrder` (rule 5.7), and
  Stream values are written in place instead of by entity reference or
  XLink (rule 5.11). Java stops with an error on both.

See [ST 2001-1 rules](/regxmllib-rs/v0.3.1/reference/rules.md) for the full list.
