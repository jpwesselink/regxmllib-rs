use std::collections::HashMap;

use smpte_types::{Auid, Ul};

use crate::{
    ber::{read_ber_length, read_u16_be},
    KlvError, MemoryTriplet,
};

/// Maps 2-byte local tags to their corresponding [`Ul`] identifiers.
pub type LocalTagRegister = HashMap<u16, Ul>;

/// A KLV local set: a collection of items keyed by resolved [`Auid`]s.
///
/// Local sets use local tags (resolved via a [`LocalTagRegister`]) rather
/// than full 16-byte keys (SMPTE ST 336; ST 377-1:2011 §6.3.5). How tags
/// and lengths are coded is in byte 6 of the set key (ST 336 Table 5): MXF
/// header metadata uses 53h, 2-byte tags and 2-byte lengths.
#[derive(Debug, Clone)]
pub struct LocalSet {
    /// The key of the set.
    pub key: Auid,
    /// The items in the order of the set, each keyed by the UL its local tag
    /// stands for.
    pub items: Vec<MemoryTriplet>,
}

impl LocalSet {
    /// Parse a local set from the value bytes of a KLV triplet, resolving
    /// local tags to ULs using `tag_register`.
    pub fn from_triplet(
        triplet: &MemoryTriplet,
        tag_register: &LocalTagRegister,
    ) -> Result<Self, KlvError> {
        let mut cursor = triplet.value_cursor();
        let total = triplet.value.len() as u64;
        let mut items = Vec::new();

        let coding = match triplet.key.as_ul() {
            Some(ul) => ul.as_bytes()[5],
            None => 0x53,
        };
        while cursor.position() < total {
            let local_tag = read_field(&mut cursor, (coding >> 3) & 3, Field::Tag)?;
            let local_len = read_field(&mut cursor, (coding >> 5) & 3, Field::Length)?;
            // The item must fit in what is left of the set.
            if local_len > total - cursor.position() {
                return Err(KlvError::Io(std::io::ErrorKind::UnexpectedEof.into()));
            }
            let mut local_val = vec![0u8; local_len as usize];
            std::io::Read::read_exact(&mut cursor, &mut local_val)?;

            // A primer names 2-byte tags only.
            let local_tag = u16::try_from(local_tag).map_err(|_| {
                KlvError::Io(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("local tag 0x{local_tag:X} does not fit in two bytes"),
                ))
            })?;
            let ul = tag_register
                .get(&local_tag)
                .ok_or(KlvError::UnknownLocalTag(local_tag))?;

            items.push(MemoryTriplet {
                key: Auid::Ul(*ul),
                value: local_val,
            });
        }

        Ok(LocalSet {
            key: triplet.key,
            items,
        })
    }
}

#[derive(Clone, Copy)]
enum Field {
    Tag,
    Length,
}

/// A local tag or length coded as byte 6 of the set key says (ST 336
/// Table 5, as Java regxmllib's LocalSet reads it): for a tag 0 is one
/// byte, 1 BER, 2 two bytes, 3 four bytes; for a length 0 is BER, 1 one
/// byte, 2 two bytes, 3 four bytes.
fn read_field(r: &mut impl std::io::Read, code: u8, field: Field) -> Result<u64, KlvError> {
    let bytes = match (field, code) {
        (Field::Tag, 1) | (Field::Length, 0) => return read_ber_length(r),
        (Field::Tag, 0) | (Field::Length, 1) => 1,
        (_, 2) => return read_u16_be(r).map(u64::from),
        _ => 4,
    };
    let mut b = [0u8; 4];
    r.read_exact(&mut b[4 - bytes..])?;
    Ok(u64::from(u32::from_be_bytes(b)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SET_KEY: [u8; 16] = [
        0x06, 0x0E, 0x2B, 0x34, 0x02, 0x53, 0x01, 0x01, 0x0D, 0x01, 0x01, 0x01, 0x01, 0x01, 0x2F,
        0x00,
    ];

    fn set(len: u16, present: usize) -> MemoryTriplet {
        let mut v = Vec::new();
        v.extend(0x3C0Au16.to_be_bytes());
        v.extend(len.to_be_bytes());
        v.extend(vec![0xAB; present]);
        MemoryTriplet::new(Auid::from_bytes(SET_KEY), v)
    }

    fn register() -> LocalTagRegister {
        let mut r = LocalTagRegister::new();
        r.insert(0x3C0A, Ul::from_bytes([0x06; 16]));
        r
    }

    #[test]
    fn parses_an_item() {
        let s = LocalSet::from_triplet(&set(16, 16), &register()).unwrap();
        assert_eq!(s.items.len(), 1);
        assert_eq!(s.items[0].value, vec![0xAB; 16]);
    }

    #[test]
    fn an_item_longer_than_the_set_is_an_error() {
        for (len, present) in [(0xFFFF, 16), (17, 16)] {
            match LocalSet::from_triplet(&set(len, present), &register()) {
                Err(KlvError::Io(e)) => assert_eq!(e.kind(), std::io::ErrorKind::UnexpectedEof),
                other => panic!("expected an error, got {other:?}"),
            }
        }
    }

    fn coded(byte6: u8, value: Vec<u8>) -> MemoryTriplet {
        let mut key = SET_KEY;
        key[5] = byte6;
        MemoryTriplet::new(Auid::from_bytes(key), value)
    }

    /// Byte 6 of the key says how tags and lengths are coded: 13h is 2-byte
    /// tags with BER lengths, 73h 2-byte tags with 4-byte lengths, 23h
    /// 1-byte tags and lengths (ST 336 Table 5).
    #[test]
    fn reads_the_coding_the_key_names() {
        let mut r = register();
        r.insert(0x0A, Ul::from_bytes([0x07; 16]));
        let cases = [
            (0x13, vec![0x3C, 0x0A, 0x82, 0x00, 0x02, 1, 2]),
            (0x73, vec![0x3C, 0x0A, 0, 0, 0, 2, 1, 2]),
            (0x23, vec![0x0A, 2, 1, 2]),
            (0x53, vec![0x3C, 0x0A, 0, 2, 1, 2]),
        ];
        for (byte6, value) in cases {
            let s = LocalSet::from_triplet(&coded(byte6, value), &r).unwrap();
            assert_eq!(s.items.len(), 1, "{byte6:02x}");
            assert_eq!(s.items[0].value, [1, 2], "{byte6:02x}");
        }
    }
}
