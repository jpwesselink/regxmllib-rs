use std::io::{Read, Seek, SeekFrom};

use smpte_types::Auid;

use crate::{ber::read_ber_length_with_size, KlvError, MemoryTriplet};

const DEFAULT_MAX_VALUE_LEN: u64 = 256 * 1024 * 1024; // 256 MiB

/// The key and length of a KLV triplet whose value has not been read yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KlvHeader {
    pub key: Auid,
    /// Length of the value in bytes, as declared by the BER length.
    pub length: u64,
}

/// Sequential KLV triplet reader over any `Read + Seek` source.
pub struct KlvStream<R: Read + Seek> {
    inner: R,
    position: u64,
    max_value_len: u64,
}

impl<R: Read + Seek> KlvStream<R> {
    pub fn new(r: R) -> Self {
        KlvStream {
            inner: r,
            position: 0,
            max_value_len: DEFAULT_MAX_VALUE_LEN,
        }
    }

    pub fn with_max_value_len(mut self, max: u64) -> Self {
        self.max_value_len = max;
        self
    }

    /// Bytes consumed since the stream was created: keys, lengths as
    /// encoded in the stream, and values read or skipped.
    pub fn position(&self) -> u64 {
        self.position
    }

    pub fn into_inner(self) -> R {
        self.inner
    }

    /// Read the next KLV triplet, or return `None` at end-of-stream.
    ///
    /// A value longer than the configured maximum is an error; use
    /// [`read_header`](Self::read_header) and
    /// [`skip_value`](Self::skip_value) to pass over values without
    /// reading them.
    pub fn read_triplet(&mut self) -> Result<Option<MemoryTriplet>, KlvError> {
        match self.read_header()? {
            Some(header) => self.read_value(header).map(Some),
            None => Ok(None),
        }
    }

    /// Read the key and length of the next KLV triplet, or return `None`
    /// at end-of-stream. Follow it with [`read_value`](Self::read_value)
    /// or [`skip_value`](Self::skip_value) before reading the next one.
    pub fn read_header(&mut self) -> Result<Option<KlvHeader>, KlvError> {
        let mut key_bytes = [0u8; 16];
        match self.inner.read(&mut key_bytes[..1]) {
            Ok(0) => return Ok(None),
            Ok(_) => {}
            Err(e) => return Err(KlvError::Io(e)),
        }
        self.inner
            .read_exact(&mut key_bytes[1..])
            .map_err(|_| KlvError::UnexpectedEof)?;

        let key = Auid::from_bytes(key_bytes);
        let (length, length_size) = read_ber_length_with_size(&mut self.inner)?;
        self.position += 16 + length_size;

        Ok(Some(KlvHeader { key, length }))
    }

    /// Read the value of the triplet whose header was just read.
    pub fn read_value(&mut self, header: KlvHeader) -> Result<MemoryTriplet, KlvError> {
        if header.length > self.max_value_len {
            return Err(KlvError::ValueTooLarge(header.length, self.max_value_len));
        }

        let mut value = vec![0u8; header.length as usize];
        self.inner.read_exact(&mut value)?;
        self.position += header.length;

        Ok(MemoryTriplet {
            key: header.key,
            value,
        })
    }

    /// Seek over the value of the triplet whose header was just read,
    /// without reading it. Any length is accepted: a value that runs past
    /// the end of the source leaves the stream at its end.
    pub fn skip_value(&mut self, header: KlvHeader) -> Result<(), KlvError> {
        let offset = i64::try_from(header.length)
            .map_err(|_| KlvError::ValueTooLarge(header.length, i64::MAX as u64))?;
        self.inner.seek(SeekFrom::Current(offset))?;
        self.position += header.length;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    const KEY_A: [u8; 16] = [
        0x06, 0x0E, 0x2B, 0x34, 0x02, 0x53, 0x01, 0x01, 0x0D, 0x01, 0x01, 0x01, 0x01, 0x01, 0x2F,
        0x00,
    ];
    const KEY_B: [u8; 16] = [
        0x06, 0x0E, 0x2B, 0x34, 0x01, 0x02, 0x01, 0x01, 0x0D, 0x01, 0x03, 0x01, 0x15, 0x01, 0x05,
        0x00,
    ];

    #[test]
    fn position_counts_the_length_as_encoded() {
        // 16 written with a 4-byte long form, as MXF writers do.
        let mut data = KEY_A.to_vec();
        data.extend([0x83, 0x00, 0x00, 0x10]);
        data.extend([0xAA; 16]);
        data.extend(KEY_B);
        data.push(0x02);
        data.extend([0xBB; 2]);

        let mut klv = KlvStream::new(Cursor::new(data));
        let a = klv.read_triplet().unwrap().unwrap();
        assert_eq!(a.key, Auid::from_bytes(KEY_A));
        assert_eq!(a.value, vec![0xAA; 16]);
        assert_eq!(klv.position(), 16 + 4 + 16);

        let b = klv.read_triplet().unwrap().unwrap();
        assert_eq!(b.value, vec![0xBB; 2]);
        assert_eq!(klv.position(), 16 + 4 + 16 + 16 + 1 + 2);
        assert!(klv.read_triplet().unwrap().is_none());
    }

    #[test]
    fn a_value_over_the_maximum_is_refused_but_can_be_skipped() {
        let mut data = KEY_B.to_vec();
        data.extend([0x83, 0x00, 0x01, 0x00]);
        data.extend([0x00; 256]);
        data.extend(KEY_A);
        data.extend([0x01, 0xCC]);

        let mut klv = KlvStream::new(Cursor::new(data.clone())).with_max_value_len(16);
        assert!(matches!(
            klv.read_triplet(),
            Err(KlvError::ValueTooLarge(256, 16))
        ));

        let mut klv = KlvStream::new(Cursor::new(data)).with_max_value_len(16);
        let header = klv.read_header().unwrap().unwrap();
        assert_eq!(header.key, Auid::from_bytes(KEY_B));
        assert_eq!(header.length, 256);
        klv.skip_value(header).unwrap();
        assert_eq!(klv.position(), 16 + 4 + 256);
        let next = klv.read_triplet().unwrap().unwrap();
        assert_eq!(next.key, Auid::from_bytes(KEY_A));
        assert_eq!(next.value, vec![0xCC]);
    }

    #[test]
    fn skipping_past_the_end_ends_the_stream() {
        let mut data = KEY_B.to_vec();
        // 4 GiB declared, nothing behind it.
        data.extend([0x85, 0x01, 0x00, 0x00, 0x00, 0x00]);

        let mut klv = KlvStream::new(Cursor::new(data));
        let header = klv.read_header().unwrap().unwrap();
        assert_eq!(header.length, 1 << 32);
        klv.skip_value(header).unwrap();
        assert!(klv.read_header().unwrap().is_none());
    }
}
