/// An IDAU: an AUID in the byte order of a UUID (SMPTE ST 377-1), as an
/// Indirect value's type is stored: a UL with its halves swapped, a UUID
/// as is (Java `IDAU`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Idau([u8; 16]);

impl Idau {
    /// Wraps 16 bytes in IDAU storage order (ST 377-1:2011 §4.2.1, Tables 1 and 2).
    pub fn from_bytes(b: [u8; 16]) -> Self {
        Idau(b)
    }

    /// The 16 bytes in IDAU storage order.
    pub fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }

    /// A UL: bit 7 of byte 9 (1-based) is clear. That byte is the first
    /// of a swapped UL (06h) and the variant of a UUID (10xxxxxxb). Java's
    /// `IDAU.isUL` tests byte 10, which in a UUID is arbitrary.
    pub fn is_ul(&self) -> bool {
        self.0[8] & 0x80 == 0
    }

    /// True if this IDAU holds a UUID (the opposite of [`Idau::is_ul`]).
    pub fn is_uuid(&self) -> bool {
        !self.is_ul()
    }

    /// The AUID: the halves swapped back.
    pub fn as_auid(&self) -> crate::Auid {
        let mut b = [0u8; 16];
        b[..8].copy_from_slice(&self.0[8..]);
        b[8..].copy_from_slice(&self.0[..8]);
        crate::Auid::from_bytes(b)
    }

    /// The IDAU of a UL or a UUID URN (Java `IDAU.fromURN`).
    pub fn from_urn(s: &str) -> Option<Self> {
        if let Ok(ul) = crate::Ul::from_urn(s) {
            let u = ul.as_bytes();
            let mut b = [0u8; 16];
            b[..8].copy_from_slice(&u[8..]);
            b[8..].copy_from_slice(&u[..8]);
            return Some(Idau(b));
        }
        crate::Uuid::from_urn(s).map(|u| Idau(*u.as_inner().as_bytes()))
    }
}

impl std::fmt::Display for Idau {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_ul() {
            write!(f, "{}", self.as_auid())
        } else {
            write!(f, "urn:uuid:{}", uuid::Uuid::from_bytes(self.0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ul_is_stored_with_its_halves_swapped() {
        let urn = "urn:smpte:ul:060e2b34.01040101.01100200.00000000";
        let idau = Idau::from_urn(urn).unwrap();
        assert!(idau.is_ul());
        assert_eq!(idau.as_bytes()[..4], [0x01, 0x10, 0x02, 0x00]);
        assert_eq!(idau.to_string(), urn);
        assert_eq!(idau.as_auid().to_string(), urn);
    }

    #[test]
    fn a_uuid_is_stored_as_is() {
        let urn = "urn:uuid:ffdd41e1-ae2c-49c6-ae58-78e041454179";
        let idau = Idau::from_urn(urn).unwrap();
        assert!(idau.is_uuid());
        assert_eq!(idau.as_bytes()[0], 0xff);
        assert_eq!(idau.to_string(), urn);
    }
}
