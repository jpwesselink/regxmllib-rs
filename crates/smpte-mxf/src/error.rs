use thiserror::Error;

use smpte_klv::KlvError;

/// Error from reading the MXF file structure.
#[derive(Debug, Error)]
pub enum MxfError {
    /// Reading the KLV data failed.
    #[error("KLV error: {0}")]
    Klv(#[from] KlvError),
    /// The source failed, ended early, or a Batch header does not match its
    /// items.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// No partition pack key in the first 65536 bytes, the longest run-in
    /// ST 377-1:2011 §6.5 allows.
    #[error("no partition pack found within run-in (first 65536 bytes)")]
    PartitionNotFound,
    /// A partition pack key with an unknown kind (byte 14) or status (byte 15)
    /// (ST 377-1:2011 §7.1, Table 4).
    #[error("invalid or unexpected partition pack key")]
    InvalidPartitionKey,
    /// A structure is missing or shorter than its header says; the value names
    /// what.
    #[error("truncated MXF: {0}")]
    Truncated(&'static str),
    /// An MXF version that is not supported: major, then minor. No function
    /// of this crate returns it at present.
    #[error("unsupported MXF version {0}.{1}")]
    UnsupportedVersion(u16, u16),
    /// A header partition without a primer pack. No function of this crate
    /// returns it at present.
    #[error("missing primer pack in header partition")]
    MissingPrimerPack,
}
