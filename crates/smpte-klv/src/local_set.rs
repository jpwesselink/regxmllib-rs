use std::collections::HashMap;

use smpte_types::{Auid, Ul};

use crate::{ber::read_u16_be, KlvError, MemoryTriplet};

/// Maps 2-byte local tags to their corresponding [`Ul`] identifiers.
pub type LocalTagRegister = HashMap<u16, Ul>;

/// A KLV local set: a collection of items keyed by resolved [`Auid`]s.
///
/// Local sets use 2-byte tags (resolved via a [`LocalTagRegister`]) rather
/// than full 16-byte keys (SMPTE ST 336 §6.3.3).
#[derive(Debug, Clone)]
pub struct LocalSet {
    pub key: Auid,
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

        while cursor.position() < total {
            let local_tag = read_u16_be(&mut cursor)?;
            let local_len = read_u16_be(&mut cursor)?;
            // The item must fit in what is left of the set.
            if u64::from(local_len) > total - cursor.position() {
                return Err(KlvError::Io(std::io::ErrorKind::UnexpectedEof.into()));
            }
            let mut local_val = vec![0u8; usize::from(local_len)];
            std::io::Read::read_exact(&mut cursor, &mut local_val)?;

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
}
