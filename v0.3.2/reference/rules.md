> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.2/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.2/llms-full.txt.

# ST 2001-1 rules

SMPTE ST 2001-1 defines RegXML with two sets of rules: data mapping rules
(clause 8), which turn objects into XML, and model mapping rules (clause 9,
informative), which turn a metadictionary into an XML Schema. The rule
numbers are the same in the 2013 and 2015 editions.

regxmllib-rs writes RegXML fragments, as Java regxmllib does: the RegXML of
one object (the `Preface`, or an essence descriptor) and everything it
references. A fragment uses rules 3 to 5. Rules 1 and 2 (internal DTD, root
element of a whole RegXML document) are not applied.

## Data mapping rules (clause 8)

| Rule | Category | regxmllib-rs |
| - | - | - |
| 1 | Internal DTD | Not applied (fragments only). |
| 2 | Root element | Not applied (fragments only). |
| 3 | Object | An element named after the class, in its register namespace. `reg:uid` is written when the class has a unique identifier property other than `InstanceID`, such as `PackageID`. `reg:path` (optional) is not written. |
| 4 | Property | An element named after the property. Property aliases are read from the registers. |
| 4.1 | `Preface::ByteOrder` | `BigEndian` for `0x4D4D` ("MM"), `LittleEndian` for `0x4949` ("II"), as Java regxmllib writes it. The text of the rule maps `#x4949` to `BigEndian` and `#x4D4D` to `LittleEndian`. |
| 5.1 | Character | The character; characters XML cannot hold are escaped as `$#x…;` with `reg:escaped="true"`. |
| 5.2 | Enumeration | The element name. A value no element has gives `UNDEFINED`. A `Boolean` is true for any value but 0. |
| 5.3 | Extendible Enumeration | The UL of the value, with the label's name in a comment after it when the Labels register has one, as Java regxmllib writes it. The rule asks for the name itself (`Usage_SubClip`). |
| 5.4 | Fixed Array | Strong references: the referenced objects (5.4.1). Otherwise one element per item, named after the element type (5.4.2). |
| 5.5 | Indirect | `reg:actualType` with the actual type's name, and the value by rule 5 for that type. Little-endian values are read as such. |
| 5.6 | Integer | Decimal, with the size and sign of the integer type. |
| 5.7 | Opaque | The bytes in hexadecimal. `reg:actualType` and `reg:byteOrder` are not written. (Java regxmllib stops with an error.) |
| 5.8 | Record | Well-known records (AUID, UUID, PackageID, Rational, DateStruct, TimeStruct, TimeStamp, VersionType) as text, others as one element per member. |
| 5.9 | Rename | The rule of the renamed type. |
| 5.10 | Set | As an array: the referenced objects, or one element per item. |
| 5.11 | Stream | The bytes in hexadecimal, in the element. Neither 5.11.1 (entity reference) nor 5.11.2 (XLink) is implemented. (Java regxmllib stops with an error.) |
| 5.12 | String | The text up to the first NUL, escaped as in 5.1. Invalid UTF-8 becomes U+FFFD. |
| 5.13 | Strong Object Reference | The referenced object, by rule 3. An object reached by a second strong reference stops the conversion; a cycle is cut with a `CircularStrongReference` event. |
| 5.14 | Variable Array | As 5.4. |
| 5.15 | Weak Object Reference | The unique identifier of the target object (for a package, its UMID), looked up in the file. |

Float and LensSerialFloat types, which ST 2001-1 does not cover: a float is
written as a decimal number, a LensSerialFloat as hexadecimal (Java
regxmllib stops with an error on LensSerialFloat).

## Model mapping rules (clause 9)

`GenerateDictionaryXMLSchema` and `XmlSchemaBuilder` apply rules 4 to 6 to
each metadictionary. Rules 1 and 2 (baseline types and global attributes)
are in `reg.xsd`, written from the schema fragments of the standard,
with the types of rule 6.8.1 and the include of the metadictionary schema
(document element ST 2001-1a). Rule 3 (root element) is not
applied, since the output is fragments.

| Rule | Definition | regxmllib-rs |
| - | - | - |
| 4 | Class | An element per class, with its properties. `reg:uid` is optional when the unique identifier property is optional. |
| 5 | Property, Property Alias | An element per property. |
| 6.1 | Character | Implemented. |
| 6.2 | Enumeration | Implemented. |
| 6.3 | Extendible Enumeration | Any AUID, matching what rule 5.3 writes. The rule gives a union of the element names. |
| 6.4 | Fixed Array | Implemented. |
| 6.5 | Indirect | Mixed content with `processContents="skip"`, as the rule gives it. |
| 6.6 | Integer | The XSD integer type of the size, or hexadecimal. Sizes other than 1, 2, 4 and 8 bytes (`UInt48`) get a range check. |
| 6.7 | Opaque | Implemented. |
| 6.8 | Record | Implemented; 6.8.1 for the well-known records. |
| 6.9 to 6.15 | Rename, Set, Stream, String, Strong and Weak Object Reference, Variable Array | Implemented. |

Where these differ from Java's schemas, see
[Differences from Java regxmllib](/regxmllib-rs/v0.3.2/explanation/java-differences.md#xml-schemas).
