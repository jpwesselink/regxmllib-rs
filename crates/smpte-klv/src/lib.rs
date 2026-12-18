#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

/// BER lengths and big-endian integers.
pub mod ber;
/// [`KlvError`].
pub mod error;
/// [`LocalSet`] and [`LocalTagRegister`].
pub mod local_set;
/// [`KlvStream`] and [`KlvHeader`].
pub mod stream;
/// [`MemoryTriplet`].
pub mod triplet;

pub use error::KlvError;
pub use local_set::{LocalSet, LocalTagRegister};
pub use stream::{KlvHeader, KlvStream};
pub use triplet::MemoryTriplet;
