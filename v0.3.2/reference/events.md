> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.2/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.2/llms-full.txt.

# Event codes

The conversion reports what it runs into as events. The codes and their
severities are those of Java regxmllib's `FragmentBuilder` and
`MXFFragmentBuilder`. This page is generated from
`crates/regxml/src/event.rs` when the site is built: 22 codes, of which regxmllib-rs raises 12.
How to see and handle them: [Read the events](/regxmllib-rs/v0.3.2/how-to/events.md).

## Severities

| Severity | Codes | The CLI |
| --- | --- | --- |
| `Info` | 2 | Logged at INFO; the conversion goes on. |
| `Warn` | 1 | Logged at WARN; the conversion goes on. |
| `Error` | 16 | Logged at ERROR; the conversion goes on. |
| `Fatal` | 3 | Logged at ERROR; the conversion stops and the command fails. |



## Codes

"Raised by" names the builder that reports the code. A code that is not
raised is declared for parity with Java but not reported by regxmllib-rs:
the fatal codes for a missing partition pack, primer pack or root object
are errors returned by `MxfFragmentBuilder` instead (see
[Errors that are not events](/regxmllib-rs/v0.3.2/how-to/events.md#errors-that-are-not-events)).

| Code | Severity | Raised by | Description |
| --- | --- | --- | --- |
| `UnknownGroup` | Info | `FragmentBuilder` | A set whose key no class definition has; it is left out. |
| `UnknownProperty` | Info | `FragmentBuilder` | A property that no definition has; its key and value go in a comment. |
| `VersionByteMismatch` | Warn | `FragmentBuilder` | A set or property key whose version byte differs from the definition's. |
| `UnexpectedDefinition` | Error | *not raised* | A definition of the wrong kind where a class, property or type was expected. Not reported by this crate at present. |
| `CircularStrongReference` | Error | `FragmentBuilder` | A strong reference to an object that is already being written. |
| `UnexpectedByteOrder` | Error | `FragmentBuilder` | A `ByteOrder` property that says little-endian, which MXF does not use. |
| `UnknownType` | Error | `FragmentBuilder`, `XmlSchemaBuilder` | A property whose type no definition has. |
| `MissingUnique` | Error | *not raised* | A weak reference target without a unique identifier property. Not reported by this crate at present. |
| `MissingPrimaryPackage` | Error | `FragmentBuilder` | The package that `PrimaryPackage` points to is not in the file. |
| `ValueLengthMismatch` | Error | `FragmentBuilder` | A value whose length does not fit its type. |
| `UnsupportedCharType` | Error | *not raised* | A character type this crate cannot decode. Not reported by this crate at present. |
| `UnsupportedEnumType` | Error | `FragmentBuilder` | An enumeration whose element type is not an integer type. |
| `UnknownEnumValue` | Error | `FragmentBuilder` | An enumeration value that the definition does not list. |
| `InvalidIdau` | Error | `FragmentBuilder` | An Indirect value whose type is not a valid IDAU. |
| `InvalidIntegerValue` | Error | *not raised* | An integer value that cannot be read. Not reported by this crate at present. |
| `UnsupportedStringType` | Error | *not raised* | A string type this crate cannot decode. Not reported by this crate at present. |
| `InvalidStrongReferenceType` | Error | *not raised* | A strong reference type whose target is not a class. Not reported by this crate at present. |
| `StrongReferenceNotFound` | Error | `FragmentBuilder` | A strong reference to an object that is not in the partition. |
| `MissingRootObject` | Fatal | *not raised* | No Preface (or essence descriptor) to start from. Not reported as an event by this crate at present; it is an error of `MxfFragmentBuilder` instead. |
| `MissingPartitionPack` | Fatal | *not raised* | No partition pack. Not reported as an event by this crate at present; it is an error of `MxfFragmentBuilder` instead. |
| `MissingPrimerPack` | Fatal | *not raised* | No primer pack. Not reported as an event by this crate at present; it is an error of `MxfFragmentBuilder` instead. |
| `MalformedSet` | Error | *not raised* | A local set that cannot be parsed. Not reported by this crate at present. |



In Rust the codes are the variants of `regxml::EventCode`, and
`EventCode::severity()` gives the severity.
