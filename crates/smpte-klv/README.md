# smpte-klv

Reads KLV (key, length, value) data as MXF files use it.

- `ber`: BER lengths, short and long form (SMPTE ST 336; for MXF,
  ST 377-1:2011 §6.3.4), and big-endian integers.
- `KlvStream`: reads triplets one after the other from any `Read + Seek`
  source, or reads a key and length and skips the value.
- `LocalSet`: splits the value of a local set into its items and maps each
  local tag to its UL (ST 377-1:2011 §6.3.5). Tags and lengths are read in the
  coding that byte 6 of the set key names; MXF header metadata uses 2-byte
  tags and 2-byte lengths.

This crate is part of [regxmllib-rs](https://github.com/jpwesselink/regxmllib-rs),
a Rust port of [sandflow/regxmllib](https://github.com/sandflow/regxmllib) by
Pierre-Anthony Lemieux. API documentation is on
[docs.rs](https://docs.rs/smpte-klv).

## Example

```rust
use std::io::Cursor;
use smpte_klv::{ber::read_ber_length, KlvStream};

// Short form: one byte.
assert_eq!(read_ber_length(&mut Cursor::new([0x10])).unwrap(), 16);
// Long form: 83h, then three length bytes.
assert_eq!(read_ber_length(&mut Cursor::new([0x83, 0x00, 0x01, 0x00])).unwrap(), 256);

// One triplet: a 16-byte key, a BER length of 2, two value bytes.
let mut data = vec![0x06, 0x0E, 0x2B, 0x34, 0x01, 0x01, 0x01, 0x02,
                    0x03, 0x01, 0x02, 0x10, 0x01, 0x00, 0x00, 0x00];
data.extend([0x02, 0xAA, 0xBB]);

let mut klv = KlvStream::new(Cursor::new(data));
let triplet = klv.read_triplet().unwrap().unwrap();
assert_eq!(triplet.value, [0xAA, 0xBB]);
assert!(klv.read_triplet().unwrap().is_none());
```

## Licence

MIT. Third-party material and its licences are listed in
[THIRD-PARTY-NOTICES](https://github.com/jpwesselink/regxmllib-rs/blob/main/THIRD-PARTY-NOTICES).
