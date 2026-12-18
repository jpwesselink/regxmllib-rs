#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

/// [`Auid`]: a UL or a UUID.
pub mod auid;
/// [`Idau`]: an AUID in UUID byte order.
pub mod idau;
/// [`Ul`]: the SMPTE Universal Label.
pub mod ul;
/// [`Umid`]: the SMPTE Unique Material Identifier.
pub mod umid;
/// [`Uuid`]: a UUID, with the swap MXF applies inside an AUID.
pub mod uuid;

pub use auid::Auid;
/// IEEE 754 half-precision float (binary16), the `HalfFloat` type of the
/// SMPTE Types register.
pub use half::f16 as HalfFloat;
pub use idau::Idau;
pub use ul::Ul;
pub use umid::Umid;
pub use uuid::Uuid;
