/// A UUID (IETF RFC 4122), held in RFC 4122 byte order.
///
/// In a property of type AUID, MXF stores a UUID with bytes 0–7 and 8–15
/// swapped (ST 377-1:2011 §4.2.1, Table 2). [`Uuid::from_bytes_mxf`] undoes
/// that swap; [`Uuid::from_bytes`] takes the bytes as they are.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Uuid(uuid::Uuid);

impl Uuid {
    /// Construct from the 16 bytes of an AUID that holds a UUID, swapping
    /// the halves back.
    pub fn from_bytes_mxf(b: [u8; 16]) -> Self {
        let mut swapped = [0u8; 16];
        swapped[..8].copy_from_slice(&b[8..]);
        swapped[8..].copy_from_slice(&b[..8]);
        Uuid(uuid::Uuid::from_bytes(swapped))
    }

    /// Construct directly from RFC 4122 bytes (no swap).
    pub fn from_bytes(b: [u8; 16]) -> Self {
        Uuid(uuid::Uuid::from_bytes(b))
    }

    /// The UUID in RFC 4122 byte order.
    pub fn as_inner(&self) -> &uuid::Uuid {
        &self.0
    }

    /// Parse from `urn:uuid:xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx` (Java
    /// `UUID.fromURN`).
    pub fn from_urn(s: &str) -> Option<Self> {
        let inner = s.strip_prefix("urn:uuid:")?;
        uuid::Uuid::try_parse(inner).ok().map(Uuid)
    }
}

impl std::fmt::Display for Uuid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::fmt::Debug for Uuid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Uuid({})", self.0)
    }
}
