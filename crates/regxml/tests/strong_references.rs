//! A Strong Reference is one-to-one (ST 377-1:2011 §4.1). Header metadata
//! in which an object is the target of two strong references is refused:
//! written out twice per reference, a chain of sets that each reference
//! the next one twice doubles the output at every set.

use std::io::{Cursor, Write};
use std::path::PathBuf;

use regxml::{MxfFragmentBuilder, MxfFragmentError, MxfFragmentOptions, PartitionTarget, RootMode};
use regxml_dict::{importer::import_registers, MetaDictionary};

const HEADER_PP: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x02, 0x05, 0x01, 0x01, 0x0D, 0x01, 0x02, 0x01, 0x01, 0x02, 0x04, 0x00,
];
const PRIMER: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x02, 0x05, 0x01, 0x01, 0x0D, 0x01, 0x02, 0x01, 0x01, 0x05, 0x01, 0x00,
];
const PREFACE: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x02, 0x53, 0x01, 0x01, 0x0D, 0x01, 0x01, 0x01, 0x01, 0x01, 0x2F, 0x00,
];
const SEQUENCE: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x02, 0x53, 0x01, 0x01, 0x0D, 0x01, 0x01, 0x01, 0x01, 0x01, 0x0F, 0x00,
];
/// InstanceID, Preface ContentStorage, Sequence StructuralComponents.
const INSTANCE_ID: (u16, [u8; 16]) = (
    0x3C0A,
    [
        0x06, 0x0E, 0x2B, 0x34, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x15, 0x02, 0x00, 0x00, 0x00,
        0x00,
    ],
);
const CONTENT_STORAGE: (u16, [u8; 16]) = (
    0x1901,
    [
        0x06, 0x0E, 0x2B, 0x34, 0x01, 0x01, 0x01, 0x02, 0x06, 0x01, 0x01, 0x04, 0x02, 0x01, 0x00,
        0x00,
    ],
);
const COMPONENTS: (u16, [u8; 16]) = (
    0x1001,
    [
        0x06, 0x0E, 0x2B, 0x34, 0x01, 0x01, 0x01, 0x02, 0x06, 0x01, 0x01, 0x04, 0x06, 0x09, 0x00,
        0x00,
    ],
);

fn dictionary() -> MetaDictionary {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../resources/registers");
    let read = |n: &str| std::fs::read(dir.join(n)).unwrap();
    import_registers(&[
        &read("Types.xml"),
        &read("Elements.xml"),
        &read("Groups.xml"),
    ])
    .unwrap()
}

fn klv(out: &mut Vec<u8>, key: &[u8; 16], value: &[u8]) {
    out.extend_from_slice(key);
    out.push(0x84);
    out.extend_from_slice(&(value.len() as u32).to_be_bytes());
    out.extend_from_slice(value);
}

fn item(set: &mut Vec<u8>, tag: u16, value: &[u8]) {
    set.extend_from_slice(&tag.to_be_bytes());
    set.extend_from_slice(&(value.len() as u16).to_be_bytes());
    set.extend_from_slice(value);
}

fn uid(i: u32) -> [u8; 16] {
    let mut u = [0x11; 16];
    u[12..].copy_from_slice(&i.to_be_bytes());
    u
}

/// A header partition (no footer, HeaderByteCount 0) whose Preface
/// references Sequence 1, and Sequence `i` lists `refs(i)` as its
/// StructuralComponents.
fn file(sequences: u32, refs: impl Fn(u32) -> Vec<u32>) -> Vec<u8> {
    let mut pack = Vec::new();
    pack.extend_from_slice(&1u16.to_be_bytes());
    pack.extend_from_slice(&3u16.to_be_bytes());
    pack.extend_from_slice(&[0u8; 4 + 8 + 8 + 8 + 8 + 8 + 4 + 8 + 4 + 16]);
    pack.extend_from_slice(&0u32.to_be_bytes());
    pack.extend_from_slice(&16u32.to_be_bytes());

    let mut primer = 3u32.to_be_bytes().to_vec();
    primer.extend_from_slice(&18u32.to_be_bytes());
    for (tag, ul) in [INSTANCE_ID, CONTENT_STORAGE, COMPONENTS] {
        primer.extend_from_slice(&tag.to_be_bytes());
        primer.extend_from_slice(&ul);
    }

    let mut f = Vec::new();
    klv(&mut f, &HEADER_PP, &pack);
    klv(&mut f, &PRIMER, &primer);
    let mut preface = Vec::new();
    item(&mut preface, INSTANCE_ID.0, &uid(0));
    item(&mut preface, CONTENT_STORAGE.0, &uid(1));
    klv(&mut f, &PREFACE, &preface);
    for i in 1..=sequences {
        let mut set = Vec::new();
        item(&mut set, INSTANCE_ID.0, &uid(i));
        let targets = refs(i);
        if !targets.is_empty() {
            let mut array = (targets.len() as u32).to_be_bytes().to_vec();
            array.extend_from_slice(&16u32.to_be_bytes());
            for t in targets {
                array.extend_from_slice(&uid(t));
            }
            item(&mut set, COMPONENTS.0, &array);
        }
        klv(&mut f, &SEQUENCE, &set);
    }
    f
}

/// Counts the bytes written and keeps none of them.
struct Counting(u64);

impl Write for Counting {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0 += b.len() as u64;
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn convert(bytes: Vec<u8>, dict: &MetaDictionary) -> (Result<(), MxfFragmentError>, u64) {
    let mut out = Counting(0);
    let result = MxfFragmentBuilder::from_reader(
        &mut Cursor::new(bytes),
        &mut out,
        dict,
        MxfFragmentOptions {
            partition: PartitionTarget::Header,
            root_mode: RootMode::Preface,
            ..Default::default()
        },
    );
    (result, out.0)
}

#[test]
fn an_object_referenced_twice_is_refused() {
    let dict = dictionary();
    // 40 sets: written once per reference, 2^39 copies of the last one.
    let (result, written) = convert(
        file(40, |i| if i < 40 { vec![i + 1, i + 1] } else { vec![] }),
        &dict,
    );
    let err = result
        .expect_err("a second strong reference to an object")
        .to_string();
    assert!(err.contains("more than one strong reference"), "{err}");
    // Set 40, reached first (depth first): named as the UUID it is,
    // though its first byte (11h) reads as a UL.
    assert!(
        err.contains("object urn:uuid:11111111-1111-1111-1111-111100000028 "),
        "{err}"
    );
    assert!(
        written < 64 * 1024,
        "{written} bytes written before the refusal"
    );
}

#[test]
fn a_tree_of_strong_references_converts() {
    let dict = dictionary();
    // Sequence 1 owns 2 and 3; each is written once.
    let (result, _) = convert(file(3, |i| if i == 1 { vec![2, 3] } else { vec![] }), &dict);
    result.expect("each object is the target of one strong reference");
}

#[test]
fn a_cycle_is_still_cut_with_a_warning() {
    let dict = dictionary();
    // Sequence 2 points back at Sequence 1, which is on the current path.
    let (result, _) = convert(file(2, |i| if i == 1 { vec![2] } else { vec![1] }), &dict);
    result.expect("a circular reference is reported as an event, not an error");
}
