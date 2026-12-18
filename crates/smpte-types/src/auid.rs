use crate::{Ul, Uuid};
use thiserror::Error;

/// SMPTE AUID: either a Universal Label or a UUID (ST 377-1:2011 §4.2;
/// ST 2001-1 §8.1.1).
///
/// In storage, bit 7 of byte 0 tells the two apart: `0` is a [`Ul`], `1`
/// a [`Uuid`] with its halves swapped (ST 377-1:2011 §4.2.1, Table 2).
///
/// ```
/// use smpte_types::Auid;
///
/// let id = Auid::from_urn("urn:smpte:ul:060e2b34.01010101.07020101.01040000").unwrap();
/// assert!(id.is_ul());
/// assert_eq!(id.to_string(), "urn:smpte:ul:060e2b34.01010101.07020101.01040000");
///
/// // A UUID as stored in an AUID: halves swapped, so byte 0 has bit 7 set.
/// let stored = [
///     0x8F, 0xF3, 0x8A, 0xC5, 0x1B, 0x77, 0x1E, 0x02,
///     0x07, 0x72, 0x26, 0x2E, 0x76, 0x55, 0x43, 0x6F,
/// ];
/// let id = Auid::from_bytes(stored);
/// assert_eq!(id.to_string(), "urn:uuid:0772262e-7655-436f-8ff3-8ac51b771e02");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Auid {
    /// A Universal Label.
    Ul(Ul),
    /// A UUID.
    Uuid(Uuid),
}

/// Error returned by [`Auid::from_urn`].
#[derive(Debug, Error)]
pub enum AuidParseError {
    /// The string starts with neither `urn:smpte:ul:` nor `urn:uuid:`; the
    /// value is its first 32 characters.
    #[error("invalid AUID URN — expected 'urn:smpte:ul:' or 'urn:uuid:' prefix, got: {0:?}")]
    InvalidPrefix(String),
    /// The `urn:smpte:ul:` form is malformed.
    #[error("UL parse error: {0}")]
    Ul(#[from] crate::ul::UlParseError),
    /// The `urn:uuid:` form is malformed; the value is the parser's message.
    #[error("UUID parse error: {0}")]
    Uuid(String),
}

impl Auid {
    /// Construct from 16 raw bytes, choosing UL or UUID by bit 7 of byte 0.
    pub fn from_bytes(b: [u8; 16]) -> Self {
        if b[0] & 0x80 == 0 {
            Auid::Ul(Ul::from_bytes(b))
        } else {
            Auid::Uuid(Uuid::from_bytes_mxf(b))
        }
    }

    /// Parse from `urn:smpte:ul:…` or `urn:uuid:…` format.
    pub fn from_urn(s: &str) -> Result<Self, AuidParseError> {
        if s.starts_with("urn:smpte:ul:") {
            Ok(Auid::Ul(Ul::from_urn(s)?))
        } else if let Some(inner) = s.strip_prefix("urn:uuid:") {
            let u =
                uuid::Uuid::parse_str(inner).map_err(|e| AuidParseError::Uuid(e.to_string()))?;
            Ok(Auid::Uuid(Uuid::from_bytes(*u.as_bytes())))
        } else {
            Err(AuidParseError::InvalidPrefix(s.chars().take(32).collect()))
        }
    }

    /// The UL, if this AUID holds one.
    pub fn as_ul(&self) -> Option<&Ul> {
        match self {
            Auid::Ul(ul) => Some(ul),
            _ => None,
        }
    }

    /// The UUID, if this AUID holds one.
    pub fn as_uuid(&self) -> Option<&Uuid> {
        match self {
            Auid::Uuid(uuid) => Some(uuid),
            _ => None,
        }
    }

    /// True if this AUID holds a UL.
    pub fn is_ul(&self) -> bool {
        matches!(self, Auid::Ul(_))
    }

    /// True if this AUID holds a UUID.
    pub fn is_uuid(&self) -> bool {
        matches!(self, Auid::Uuid(_))
    }
}

impl std::fmt::Display for Auid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Auid::Ul(ul) => write!(f, "{ul}"),
            Auid::Uuid(uuid) => write!(f, "urn:uuid:{uuid}"),
        }
    }
}

impl std::fmt::Debug for Auid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Auid::Ul(ul) => write!(f, "Auid::Ul({ul:?})"),
            Auid::Uuid(uuid) => write!(f, "Auid::Uuid({uuid:?})"),
        }
    }
}
