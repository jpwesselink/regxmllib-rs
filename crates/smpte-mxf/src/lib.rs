#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod batch;
/// [`MxfError`].
pub mod error;
/// KLV fill items (ST 377-1:2011 §6.3.3).
pub mod fill;
/// Partition packs (ST 377-1:2011 §7).
pub mod partition;
/// The primer pack (ST 377-1:2011 §9.2).
pub mod primer;
/// The random index pack (ST 377-1:2011 §12).
pub mod rip;
/// Finding the header and footer partitions.
pub mod seek;

pub use error::MxfError;
pub use fill::{is_fill_item, is_fill_key};
pub use partition::{is_partition_pack_key, PartitionKind, PartitionPack, PartitionStatus};
pub use primer::PrimerPack;
pub use rip::{RandomIndexPack, RipEntry};
pub use seek::{seek_footer_partition, seek_header_partition};
