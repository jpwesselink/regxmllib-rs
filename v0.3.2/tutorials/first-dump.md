> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.2/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.2/llms-full.txt.

# Your first RegXML dump

In this tutorial you install the `regxmllib-rs` command, convert an MXF file
to RegXML, and look at what comes out. It takes about ten minutes.

You need Rust 1.86 or later (for `cargo`) and git.

## 1. Install the command

```bash
cargo install regxmllib-cli
```

The crate is called `regxmllib-cli`; the command it installs is
`regxmllib-rs`. Check that it runs:

```bash
regxmllib-rs --help
```

It lists three commands: `RegXMLDump`, `XMLRegistersToDict` and
`GenerateDictionaryXMLSchema`. This tutorial uses the first one.

## 2. Get an MXF file

The repository has a few small MXF files for its tests. Clone it and go
into it:

```bash
git clone https://github.com/jpwesselink/regxmllib-rs
cd regxmllib-rs
```

The file used below is `resources/test-mxf/video1.mxf`, a JPEG 2000 picture
track file.

## 3. Convert it

```bash
regxmllib-rs RegXMLDump -i resources/test-mxf/video1.mxf -o video1.xml
```

Nothing is printed: the file had nothing to report. The RegXML is in
`video1.xml`. Without `-o` it goes to standard output.

## 4. Look at the result

Open `video1.xml`. The root element is the file's `Preface`, the top object
of MXF header metadata:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<ns1:Preface xmlns:reg="http://www.smpte-ra.org/schemas/2001-1b/2013/baseline" xmlns:ns1="http://www.smpte-ra.org/reg/395/2014/13/1/aaf">
  <ns2:InstanceID xmlns:ns2="http://www.smpte-ra.org/reg/335/2012">urn:uuid:14d51d6b-c05d-4f06-727e-3dd49c8b2024</ns2:InstanceID>
  <ns2:FormatVersion xmlns:ns2="http://www.smpte-ra.org/reg/335/2012">1.3</ns2:FormatVersion>
  <ns2:ObjectModelVersion xmlns:ns2="http://www.smpte-ra.org/reg/335/2012">1</ns2:ObjectModelVersion>
  <ns2:ContentStorageObject xmlns:ns2="http://www.smpte-ra.org/reg/335/2012">
    <ns1:ContentStorage ...>
```

A few things to notice:

- Each MXF object becomes an element named after its class (`Preface`,
  `ContentStorage`, `SourcePackage`), and each property an element named
  after the property (`InstanceID`, `FormatVersion`).
- The namespaces are those of the SMPTE registers the names come from:
  `http://www.smpte-ra.org/reg/335/2012` for elements (properties),
  `http://www.smpte-ra.org/reg/395/2014/13/1/aaf` for groups (classes).
- Objects that the file links with strong references are nested: the
  `ContentStorage` sits inside the `Preface`'s `ContentStorageObject`
  property, the packages inside `ContentStorage`, and so on.

Further down is the picture descriptor. Some values are labels, written as
a UL with the label's name in a comment after it:

```xml
<ns2:TransferCharacteristic ...>urn:smpte:ul:060e2b34.04010101.04010101.01020000<!--TransferCharacteristic_ITU709-->
</ns2:TransferCharacteristic>
<ns2:FrameLayout ...>FullFrame</ns2:FrameLayout>
```

`FullFrame` is a value of a closed enumeration and is written by name. The
label names come from the SMPTE Labels register, which is built into the
command, as are the other registers. See
[Built-in registers](/regxmllib-rs/v0.3.2/explanation/registers.md).

## 5. Convert a file with something to report

Try `class14.mxf`:

```bash
regxmllib-rs RegXMLDump -i resources/test-mxf/class14.mxf -o class14.xml
```

This time a line is printed on standard error (shown here without the
timestamp it starts with):

```
WARN regxmllib_cli: VersionByteMismatch: Property UL urn:smpte:ul:060e2b34.01010105.04030302.00000000 in file does not have the same version as in the register (0x03) (Group IADataEssenceDescriptor)
```

The file names a property with a different version byte than the register
does. The conversion goes on and the property is still written. These
messages are events; [Read the events](/regxmllib-rs/v0.3.2/how-to/events.md) explains them, and
[Event codes](/regxmllib-rs/v0.3.2/reference/events.md) lists them all.

## What you did

You installed `regxmllib-rs`, converted the header metadata of an MXF file
to RegXML, and saw how classes, properties, labels and events show up.

Next:

- [RegXML from Rust code](/regxmllib-rs/v0.3.2/tutorials/first-dump-library.md) does the same
  conversion from a Rust program.
- [Dump only the EssenceDescriptor](/regxmllib-rs/v0.3.2/how-to/essence-descriptor.md) writes just
  the descriptor of the essence.
- [Replace a Java regxmllib call](/regxmllib-rs/v0.3.2/how-to/replace-java.md) if you use the Java
  tool today.
