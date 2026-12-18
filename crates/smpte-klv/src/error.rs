use thiserror::Error;

/// Error from reading KLV data.
#[derive(Debug, Error)]
pub enum KlvError {
    /// The source failed, or ended inside a length or value.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// A BER long form gives a byte count of 0 (`80h`, unspecified length,
    /// which ST 377-1:2011 §6.3.4 forbids in MXF) or of more than 8.
    #[error("BER long-form length uses {0} octets; maximum is 8")]
    BerLengthTooLong(usize),
    /// A value is longer than the stream accepts: the declared length, then
    /// the maximum.
    #[error("value length {0} bytes exceeds configured maximum {1}")]
    ValueTooLarge(u64, u64),
    /// A local set uses a tag that the [`LocalTagRegister`](crate::LocalTagRegister)
    /// does not have.
    #[error("unknown local tag 0x{0:04X}")]
    UnknownLocalTag(u16),
    /// The source ended inside a 16-byte key.
    #[error("unexpected end of stream reading KLV key")]
    UnexpectedEof,
}
