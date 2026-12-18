use std::io::Cursor;

use smpte_klv::{
    ber::{read_u16_be, read_u32_be},
    LocalTagRegister, MemoryTriplet,
};
use smpte_types::Ul;

use crate::{batch::batch_count, MxfError};

/// Primer Pack key (SMPTE ST 377-1:2011 §9.2, Table 13).
const KEY: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x02, 0x05, 0x01, 0x01, 0x0D, 0x01, 0x02, 0x01, 0x01, 0x05, 0x01, 0x00,
];

/// MXF Primer Pack — maps 2-byte local tags to ULs (SMPTE ST 377-1:2011 §9.2, Table 13).
#[derive(Debug, Clone)]
pub struct PrimerPack {
    /// Each local tag of the partition's header metadata and the UL it stands
    /// for (ST 377-1:2011 §9.2, Table 15).
    pub local_tag_register: LocalTagRegister,
}

impl PrimerPack {
    /// Parse a primer pack from a [`MemoryTriplet`].
    ///
    /// Returns `None` if the triplet key does not match the primer pack key.
    pub fn from_triplet(triplet: &MemoryTriplet) -> Result<Option<Self>, MxfError> {
        let tpl = Ul::from_bytes(KEY);
        let ul = match triplet.key.as_ul() {
            Some(ul) => ul,
            None => return Ok(None),
        };
        // Compare all bytes except byte[7] (version).
        if !ul.equals_with_mask(&tpl, 0xFEFF) {
            return Ok(None);
        }

        let mut c = Cursor::new(triplet.value.as_slice());

        // LocalTagEntries: Batch of 2-byte tag + UL (ST 377-1:2011 §4.3, Tables 14 and 15).
        let item_count = read_u32_be(&mut c)?;
        let item_len = read_u32_be(&mut c)?;
        let remaining = triplet.value.len() as u64 - c.position();
        let item_count = batch_count(item_count, item_len, 18, remaining, "LocalTagEntries")?;

        // Local tags are u16, so no primer can hold more distinct entries than that.
        let mut register = LocalTagRegister::with_capacity(item_count.min(1 << 16));
        for _ in 0..item_count {
            let local_tag = read_u16_be(&mut c)?;
            let mut ul_bytes = [0u8; 16];
            std::io::Read::read_exact(&mut c, &mut ul_bytes)?;
            register.insert(local_tag, Ul::from_bytes(ul_bytes));
        }

        Ok(Some(PrimerPack {
            local_tag_register: register,
        }))
    }
}

#[cfg(test)]
mod tests {
    use smpte_types::Auid;

    use super::*;

    /// Primer pack with the given batch header and `items` entries behind it.
    fn primer(count: u32, item_len: u32, items: u16) -> MemoryTriplet {
        let mut v = Vec::new();
        v.extend(count.to_be_bytes());
        v.extend(item_len.to_be_bytes());
        for i in 0..items {
            v.extend((0x3C0A + i).to_be_bytes());
            v.extend([i as u8; 16]);
        }
        MemoryTriplet::new(Auid::from_bytes(KEY), v)
    }

    #[test]
    fn parses_entries() {
        let p = PrimerPack::from_triplet(&primer(2, 18, 2))
            .unwrap()
            .unwrap();
        assert_eq!(p.local_tag_register.len(), 2);
        assert_eq!(p.local_tag_register[&0x3C0B], Ul::from_bytes([1; 16]));
    }

    #[test]
    fn a_huge_count_is_an_error() {
        assert!(matches!(
            PrimerPack::from_triplet(&primer(u32::MAX, 18, 1)),
            Err(MxfError::Truncated(_))
        ));
    }

    #[test]
    fn one_entry_more_than_the_value_holds_is_an_error() {
        assert!(matches!(
            PrimerPack::from_triplet(&primer(3, 18, 2)),
            Err(MxfError::Truncated(_))
        ));
    }

    #[test]
    fn a_wrong_item_length_is_an_error() {
        assert!(matches!(
            PrimerPack::from_triplet(&primer(1, 16, 2)),
            Err(MxfError::Io(_))
        ));
    }
}
