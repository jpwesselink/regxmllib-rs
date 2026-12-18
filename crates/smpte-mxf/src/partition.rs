use std::io::Cursor;

use smpte_klv::{
    ber::{read_u16_be, read_u32_be, read_u64_be},
    MemoryTriplet,
};
use smpte_types::Ul;

use crate::{batch::batch_count, MxfError};

/// Partition Pack key template (SMPTE ST 377-1:2011 §7.1, Table 4).
/// Byte[12] = 0x01 (Partition Pack sub-type, always constant).
/// Byte[13] = kind (0x02 Header / 0x03 Body / 0x04 Footer) — skipped by MASK.
/// Byte[14] = status (0x01–0x04) — skipped by MASK.
const KEY: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x02, 0x05, 0x01, 0x01, 0x0D, 0x01, 0x02, 0x01, 0x01, 0x00, 0x00, 0x00,
];

/// `equals_with_mask` mask for partition pack detection.
/// Compares bytes 0-6, 8-12, 15; ignores byte 7 (version), 13 (kind), 14 (status).
pub const PARTITION_PACK_MASK: u16 = 0xFEF9;

/// Broad scan mask used during run-in scanning.
/// Compares bytes 0-6, 8-10; ignores byte 7 and bytes 11-15.
pub const SCAN_MASK: u16 = 0xFEE0;

/// The role of an MXF partition (SMPTE ST 377-1:2011 §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionKind {
    /// Header partition (ST 377-1:2011 §7.2).
    Header,
    /// Body partition (ST 377-1:2011 §7.3).
    Body,
    /// Footer partition (ST 377-1:2011 §7.4).
    Footer,
}

/// Whether a partition is open or closed and its header metadata complete
/// or incomplete (ST 377-1:2011 §6.2.3; byte 15 of the key, Table 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionStatus {
    /// Open, header metadata incomplete (byte 15 = 01h).
    OpenIncomplete,
    /// Closed, header metadata incomplete (byte 15 = 02h).
    ClosedIncomplete,
    /// Open, header metadata complete (byte 15 = 03h).
    OpenComplete,
    /// Closed, header metadata complete (byte 15 = 04h).
    ClosedComplete,
}

/// Parsed MXF partition pack (SMPTE ST 377-1:2011 §7.1, Table 5).
#[derive(Debug, Clone)]
pub struct PartitionPack {
    /// Header, body or footer, from byte 14 of the key.
    pub kind: PartitionKind,
    /// Open or closed, complete or incomplete, from byte 15 of the key.
    pub status: PartitionStatus,
    /// Major Version of the MXF byte-level format; 0001h.
    pub major_version: u16,
    /// Minor Version of the MXF byte-level format; 0003h for ST 377-1:2011,
    /// 0002h for SMPTE 377M-2004.
    pub minor_version: u16,
    /// KAGSize: the KLV Alignment Grid of this partition, in bytes.
    pub kag_size: u32,
    /// ThisPartition: byte offset of this partition from the start of the
    /// header partition.
    pub this_partition: u64,
    /// PreviousPartition: byte offset of the previous partition from the
    /// start of the header partition.
    pub previous_partition: u64,
    /// FooterPartition: byte offset of the footer partition from the start of
    /// the header partition, or 0 if not known.
    pub footer_partition: u64,
    /// HeaderByteCount: bytes of primer pack and header metadata, with any
    /// trailing fill.
    pub header_byte_count: u64,
    /// IndexByteCount: bytes of index table segments, with any trailing fill.
    pub index_byte_count: u64,
    /// IndexSID: the index table in this partition, or 0 for none.
    pub index_sid: u32,
    /// BodyOffset: byte offset of this partition's essence container segment
    /// from the start of the essence container.
    pub body_offset: u64,
    /// BodySID: the essence container in this partition, or 0 for none.
    pub body_sid: u32,
    /// OperationalPattern: the UL of the operational pattern of the file.
    pub operational_pattern: Ul,
    /// EssenceContainers: the ULs of the essence containers in the file.
    pub essence_containers: Vec<Ul>,
}

impl PartitionPack {
    /// Return the template [`Ul`] used for partition pack detection.
    pub fn key() -> Ul {
        Ul::from_bytes(KEY)
    }

    /// Parse a partition pack from a [`MemoryTriplet`].
    ///
    /// Returns `None` if the triplet key does not match the partition pack key.
    pub fn from_triplet(triplet: &MemoryTriplet) -> Result<Option<Self>, MxfError> {
        let tpl = Ul::from_bytes(KEY);
        let ul = match triplet.key.as_ul() {
            Some(ul) => ul,
            None => return Ok(None),
        };
        if !ul.equals_with_mask(&tpl, PARTITION_PACK_MASK) {
            return Ok(None);
        }

        // Kind is at byte[13], status at byte[14] of the triplet key.
        let kind_byte = ul.as_bytes()[13];
        let status_byte = ul.as_bytes()[14];

        let kind = match kind_byte {
            0x02 => PartitionKind::Header,
            0x03 => PartitionKind::Body,
            0x04 => PartitionKind::Footer,
            _ => return Err(MxfError::InvalidPartitionKey),
        };

        let status = match status_byte {
            0x01 => PartitionStatus::OpenIncomplete,
            0x02 => PartitionStatus::ClosedIncomplete,
            0x03 => PartitionStatus::OpenComplete,
            0x04 => PartitionStatus::ClosedComplete,
            _ => return Err(MxfError::InvalidPartitionKey),
        };

        let mut c = Cursor::new(triplet.value.as_slice());

        let major_version = read_u16_be(&mut c)?;
        let minor_version = read_u16_be(&mut c)?;
        let kag_size = read_u32_be(&mut c)?;
        let this_partition = read_u64_be(&mut c)?;
        let previous_partition = read_u64_be(&mut c)?;
        let footer_partition = read_u64_be(&mut c)?;
        let header_byte_count = read_u64_be(&mut c)?;
        let index_byte_count = read_u64_be(&mut c)?;
        let index_sid = read_u32_be(&mut c)?;
        let body_offset = read_u64_be(&mut c)?;
        let body_sid = read_u32_be(&mut c)?;

        let mut op_bytes = [0u8; 16];
        std::io::Read::read_exact(&mut c, &mut op_bytes)?;
        let operational_pattern = Ul::from_bytes(op_bytes);

        // EssenceContainers: Batch of UL (ST 377-1:2011 §4.3, Table 5).
        let ec_count = read_u32_be(&mut c)?;
        let ec_item_len = read_u32_be(&mut c)?;
        let remaining = triplet.value.len() as u64 - c.position();
        let ec_count = batch_count(ec_count, ec_item_len, 16, remaining, "EssenceContainers")?;
        let mut essence_containers = Vec::with_capacity(ec_count);
        for _ in 0..ec_count {
            let mut ul_bytes = [0u8; 16];
            std::io::Read::read_exact(&mut c, &mut ul_bytes)?;
            essence_containers.push(Ul::from_bytes(ul_bytes));
        }

        Ok(Some(PartitionPack {
            kind,
            status,
            major_version,
            minor_version,
            kag_size,
            this_partition,
            previous_partition,
            footer_partition,
            header_byte_count,
            index_byte_count,
            index_sid,
            body_offset,
            body_sid,
            operational_pattern,
            essence_containers,
        }))
    }
}

/// Returns `true` if `ul` looks like any partition pack key (broad scan).
pub fn is_partition_pack_key(ul: &Ul) -> bool {
    ul.equals_with_mask(&Ul::from_bytes(KEY), SCAN_MASK)
}

#[cfg(test)]
mod tests {
    use smpte_types::Auid;

    use super::*;

    /// Header partition pack, closed complete, with the given
    /// EssenceContainers batch header and `items` 16-byte ULs behind it.
    fn pack(count: u32, item_len: u32, items: usize) -> MemoryTriplet {
        let mut key = KEY;
        key[13] = 0x02;
        key[14] = 0x04;
        let mut v = vec![0u8; 80]; // fixed fields up to OperationalPattern
        v.extend(count.to_be_bytes());
        v.extend(item_len.to_be_bytes());
        for i in 0..items {
            v.extend([i as u8; 16]);
        }
        MemoryTriplet::new(Auid::from_bytes(key), v)
    }

    #[test]
    fn parses_essence_containers() {
        let pp = PartitionPack::from_triplet(&pack(2, 16, 2))
            .unwrap()
            .unwrap();
        assert_eq!(pp.kind, PartitionKind::Header);
        assert_eq!(pp.essence_containers.len(), 2);
        assert_eq!(pp.essence_containers[1], Ul::from_bytes([1; 16]));
    }

    #[test]
    fn an_empty_batch_is_fine() {
        let pp = PartitionPack::from_triplet(&pack(0, 0, 0))
            .unwrap()
            .unwrap();
        assert!(pp.essence_containers.is_empty());
    }

    #[test]
    fn a_huge_count_is_an_error() {
        assert!(matches!(
            PartitionPack::from_triplet(&pack(u32::MAX, 16, 1)),
            Err(MxfError::Truncated(_))
        ));
    }

    #[test]
    fn one_item_more_than_the_value_holds_is_an_error() {
        assert!(matches!(
            PartitionPack::from_triplet(&pack(3, 16, 2)),
            Err(MxfError::Truncated(_))
        ));
    }

    #[test]
    fn a_wrong_item_length_is_an_error() {
        assert!(matches!(
            PartitionPack::from_triplet(&pack(1, 32, 2)),
            Err(MxfError::Io(_))
        ));
    }
}
