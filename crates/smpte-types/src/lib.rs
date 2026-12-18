//! SMPTE identifier and primitive types.
//!
//! Provides [`Ul`], [`Auid`], [`Idau`], [`Uuid`], [`Umid`], and [`HalfFloat`]
//! for use across the regxmllib-rs workspace.

pub mod auid;
pub mod idau;
pub mod ul;
pub mod umid;
pub mod uuid;

pub use auid::Auid;
pub use half::f16 as HalfFloat;
pub use idau::Idau;
pub use ul::Ul;
pub use umid::Umid;
pub use uuid::Uuid;
