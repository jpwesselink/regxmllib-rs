//! The converter reads only the header metadata: an essence element whose
//! value is larger than the KLV value limit (256 MiB) after it must not be
//! read. The files are sparse: the huge values are served as zeros by a
//! seekable reader, nothing of that size is allocated.

use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::PathBuf;

use regxml::{MxfFragmentBuilder, MxfFragmentOptions, PartitionTarget, RootMode};
use regxml_dict::{importer::import_registers, MetaDictionary};
use smpte_klv::MemoryTriplet;
use smpte_mxf::{is_fill_item, PartitionPack, PrimerPack};
use smpte_types::Auid;

/// 8 GiB: well over the 256 MiB KLV value limit.
const HUGE: u64 = 8 << 30;

/// GC Picture essence element (ST 379-1:2009 Table 2).
const ESSENCE_KEY: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x02, 0x01, 0x01, 0x0D, 0x01, 0x03, 0x01, 0x15, 0x01, 0x05, 0x01,
];

/// Encrypted triplet (ST 429-6), a group key in the Generic Container space.
const ENCRYPTED_KEY: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x02, 0x04, 0x01, 0x07, 0x0D, 0x01, 0x03, 0x01, 0x02, 0x7E, 0x01, 0x00,
];

/// A dark KLV outside any group or essence container key space.
const DARK_KEY: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x01, 0x01, 0x01, 0x0E, 0x7F, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00,
];

fn resources() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../resources")
        .canonicalize()
        .unwrap()
}

fn dictionary() -> MetaDictionary {
    let read = |n: &str| std::fs::read(resources().join("registers").join(n)).unwrap();
    import_registers(&[
        &read("Types.xml"),
        &read("Elements.xml"),
        &read("Groups.xml"),
    ])
    .unwrap()
}

/// A seekable source of `len` bytes: `data` at its start, zeros after it.
struct Sparse {
    data: Vec<u8>,
    tail: Vec<(u64, Vec<u8>)>,
    len: u64,
    pos: u64,
}

impl Sparse {
    fn byte(&self, at: u64) -> u8 {
        if at < self.data.len() as u64 {
            return self.data[at as usize];
        }
        for (start, bytes) in &self.tail {
            if at >= *start && at < start + bytes.len() as u64 {
                return bytes[(at - start) as usize];
            }
        }
        0
    }
}

impl Read for Sparse {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = (buf.len() as u64).min(self.len.saturating_sub(self.pos)) as usize;
        for (i, b) in buf[..n].iter_mut().enumerate() {
            *b = self.byte(self.pos + i as u64);
        }
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for Sparse {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.pos = match to {
            SeekFrom::Start(p) => p,
            SeekFrom::Current(d) => self.pos.checked_add_signed(d).unwrap(),
            SeekFrom::End(d) => self.len.checked_add_signed(d).unwrap(),
        };
        Ok(self.pos)
    }
}

/// A KLV key with an 8-byte BER long-form length.
fn klv_header(key: [u8; 16], length: u64) -> Vec<u8> {
    let mut v = key.to_vec();
    v.push(0x88);
    v.extend(length.to_be_bytes());
    v
}

/// The key, value and end offset of the KLV at `at`.
fn klv_at(bytes: &[u8], at: usize) -> (MemoryTriplet, usize) {
    let key: [u8; 16] = bytes[at..at + 16].try_into().unwrap();
    let mut v = at + 16;
    let first = bytes[v] as usize;
    v += 1;
    let len = if first < 0x80 {
        first
    } else {
        let n = first & 0x7F;
        let len = bytes[v..v + n]
            .iter()
            .fold(0usize, |l, b| (l << 8) | *b as usize);
        v += n;
        len
    };
    let value = bytes[v..v + len].to_vec();
    (MemoryTriplet::new(Auid::from_bytes(key), value), v + len)
}

/// `video1.mxf` up to the end of its header metadata, and the offset of
/// the HeaderByteCount field of its header partition pack.
fn header_partition() -> (Vec<u8>, usize) {
    let bytes = std::fs::read(resources().join("test-mxf/video1.mxf")).unwrap();
    let start = smpte_mxf::seek_header_partition(&mut Cursor::new(&bytes[..])).unwrap() as usize;
    let (pp, mut at) = klv_at(&bytes, start);
    let pp_value_end = at;
    let pp = PartitionPack::from_triplet(&pp).unwrap().unwrap();
    assert!(pp.header_byte_count > 0);
    // HeaderByteCount is followed by 56 bytes and the essence container
    // batch items in the partition pack value (ST 377-1:2011 Table 4).
    let hbc_at = pp_value_end - pp.essence_containers.len() * 16 - 56;
    assert_eq!(
        u64::from_be_bytes(bytes[hbc_at..hbc_at + 8].try_into().unwrap()),
        pp.header_byte_count
    );

    let primer_start = loop {
        let (t, next) = klv_at(&bytes, at);
        if !is_fill_item(&t) {
            assert!(PrimerPack::from_triplet(&t).unwrap().is_some());
            break at;
        }
        at = next;
    };
    let end = primer_start + pp.header_byte_count as usize;
    (bytes[..end].to_vec(), hbc_at)
}

/// Header metadata followed by `tail` and an essence element of [`HUGE`]
/// bytes.
fn sparse_file(header: Vec<u8>, tail: &[(&[u8; 16], u64)]) -> Sparse {
    let mut tail_klvs = Vec::new();
    let mut at = header.len() as u64;
    for (key, length) in tail.iter().copied().chain([(&ESSENCE_KEY, HUGE)]) {
        let h = klv_header(*key, length);
        let next = at + h.len() as u64 + length;
        tail_klvs.push((at, h));
        at = next;
    }
    Sparse {
        data: header,
        tail: tail_klvs,
        len: at,
        pos: 0,
    }
}

fn convert(mut source: impl Read + Seek, dict: &MetaDictionary) -> String {
    let mut out = Vec::new();
    MxfFragmentBuilder::from_reader(
        &mut source,
        &mut out,
        dict,
        MxfFragmentOptions {
            partition: PartitionTarget::Header,
            root_mode: RootMode::Preface,
            ..Default::default()
        },
    )
    .expect("conversion of the header metadata");
    String::from_utf8(out).unwrap()
}

#[test]
fn stops_at_the_end_of_the_header_metadata() {
    let dict = dictionary();
    let (header, _) = header_partition();
    let expected = convert(Cursor::new(header.clone()), &dict);
    assert!(expected.contains("Preface"));

    assert_eq!(convert(sparse_file(header, &[]), &dict), expected);
}

#[test]
fn without_header_byte_count_stops_at_the_essence() {
    let dict = dictionary();
    let (mut header, hbc_at) = header_partition();
    let expected = convert(Cursor::new(header.clone()), &dict);
    header[hbc_at..hbc_at + 8].fill(0);

    assert_eq!(convert(sparse_file(header.clone(), &[]), &dict), expected);
    assert_eq!(
        convert(sparse_file(header, &[(&ENCRYPTED_KEY, HUGE)]), &dict),
        expected
    );
}

#[test]
fn skips_large_values_it_does_not_use() {
    let dict = dictionary();
    let (mut header, hbc_at) = header_partition();
    let expected = convert(Cursor::new(header.clone()), &dict);
    header[hbc_at..hbc_at + 8].fill(0);

    assert_eq!(
        convert(sparse_file(header, &[(&DARK_KEY, HUGE)]), &dict),
        expected
    );
}
