use thiserror::Error;

/// SMPTE Unique Material Identifier — a 32-byte identifier (SMPTE ST 330).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Umid([u8; 32]);

#[derive(Debug, Error)]
pub enum UmidParseError {
    #[error("invalid UMID URN prefix, expected 'urn:smpte:umid:'")]
    InvalidPrefix,
    #[error("wrong number of hex bytes: expected 32, got {0}")]
    WrongLength(usize),
    #[error("invalid hex digit at byte position {0}")]
    InvalidHex(usize),
}

impl Umid {
    pub fn from_bytes(b: [u8; 32]) -> Self {
        Umid(b)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Parse from `urn:smpte:umid:` followed by eight dot-separated groups
    /// of four hex bytes (Java `UMID.fromURN`).
    pub fn from_urn(s: &str) -> Result<Self, UmidParseError> {
        let hex = s
            .strip_prefix("urn:smpte:umid:")
            .ok_or(UmidParseError::InvalidPrefix)?;
        let hex = hex.replace('.', "");
        if hex.len() != 64 {
            return Err(UmidParseError::WrongLength(hex.len() / 2));
        }
        let mut bytes = [0u8; 32];
        for (i, pair) in hex.as_bytes().chunks(2).enumerate() {
            let pair = std::str::from_utf8(pair).map_err(|_| UmidParseError::InvalidHex(i))?;
            bytes[i] = u8::from_str_radix(pair, 16).map_err(|_| UmidParseError::InvalidHex(i))?;
        }
        Ok(Umid(bytes))
    }
}

impl std::fmt::Display for Umid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "urn:smpte:umid:")?;
        for (i, b) in self.0.iter().enumerate() {
            if i > 0 && i % 4 == 0 {
                write!(f, ".")?;
            }
            write!(f, "{b:02x}")?;
        }
        Ok(())
    }
}

impl std::fmt::Debug for Umid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Umid({})", self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The URN form of the Java reference, lowercase, and back.
    #[test]
    fn round_trips_its_urn() {
        let urn = "urn:smpte:umid:060a2b34.01010105.01010f20.13000000.641aff33.c46c4afc.b11b67bd.92a0e719";
        assert_eq!(Umid::from_urn(urn).unwrap().to_string(), urn);
        assert!(Umid::from_urn("urn:smpte:umid:060a2b34").is_err());
    }
}
