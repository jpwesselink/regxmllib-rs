# smpte-types

Identifier types used in MXF and RegXML: Universal Labels, AUIDs, IDAUs,
UUIDs, UMIDs and 16-bit floats.

| Type | What it is | Where it is defined |
|---|---|---|
| `Ul` | Universal Label, 16 bytes | SMPTE ST 298; storage order in ST 377-1:2011 §4.2.1 |
| `Auid` | a UL or a UUID, told apart by bit 7 of byte 0 | ST 377-1:2011 §4.2; URN form in ST 2001-1 §8.1.1 |
| `Idau` | an AUID with its halves swapped, as an Indirect value's type is stored | ST 377-1:2011 §4.2, §4.2.1 |
| `Uuid` | RFC 4122 UUID | ST 377-1:2011 §4.2.1 |
| `Umid` | basic UMID, 32 bytes | SMPTE ST 330 |
| `HalfFloat` | IEEE 754 binary16, re-exported from the `half` crate | |

Each type parses and prints the URN form that RegXML uses
(`urn:smpte:ul:…`, `urn:uuid:…`, `urn:smpte:umid:…`).

This crate is part of [regxmllib-rs](https://github.com/jpwesselink/regxmllib-rs),
a Rust port of [sandflow/regxmllib](https://github.com/sandflow/regxmllib) by
Pierre-Anthony Lemieux. API documentation is on
[docs.rs](https://docs.rs/smpte-types).

## Example

```rust
use smpte_types::Ul;

// The key of a KLV Fill item, in the dotted form SMPTE documents use.
let fill = Ul::from_dot_value("06.0E.2B.34.01.01.01.02.03.01.02.10.01.00.00.00").unwrap();
assert_eq!(fill.to_string(), "urn:smpte:ul:060e2b34.01010102.03010210.01000000");

// Byte 8 is the version; most comparisons ignore it.
let v1 = Ul::from_urn("urn:smpte:ul:060e2b34.01010101.03010210.01000000").unwrap();
assert_ne!(fill, v1);
assert!(fill.equals_ignore_version(&v1));
```

## Licence

MIT. Third-party material and its licences are listed in
[THIRD-PARTY-NOTICES](https://github.com/jpwesselink/regxmllib-rs/blob/main/THIRD-PARTY-NOTICES).
