use smpte_types::Auid;

/// A KLV triplet whose value bytes are held in heap memory.
#[derive(Debug, Clone)]
pub struct MemoryTriplet {
    /// The key.
    pub key: Auid,
    /// The value bytes; the length is `value.len()`.
    pub value: Vec<u8>,
}

impl MemoryTriplet {
    /// A triplet of `key` and `value`.
    pub fn new(key: Auid, value: Vec<u8>) -> Self {
        MemoryTriplet { key, value }
    }

    /// A reader over the value bytes.
    pub fn value_cursor(&self) -> std::io::Cursor<&[u8]> {
        std::io::Cursor::new(&self.value)
    }
}
