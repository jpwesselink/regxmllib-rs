//! Metadictionaries against the metadictionary schema of ST 2001-1
//! (document elements ST 2001-1a and ST 2001-1b): the ones Java regxmllib
//! wrote, and the ones this crate writes.

use regxml_dict::{importer::import_registers, schema::validate_metadictionary, MetaDictionary};
use std::{fs, path::PathBuf};

fn resources() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../resources")
}

/// The metadictionaries in `resources/regxml-dicts/`, by file name.
fn java_metadictionaries() -> Vec<(String, String)> {
    let mut dicts: Vec<_> = fs::read_dir(resources().join("regxml-dicts"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "xml"))
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            (name, fs::read_to_string(&p).unwrap())
        })
        .collect();
    dicts.sort();
    assert_eq!(dicts.len(), 29, "metadictionaries: {dicts:?}");
    dicts
}

/// Every violation of every document, prefixed with its name.
fn violations<'a>(docs: impl IntoIterator<Item = (&'a str, String)>) -> Vec<String> {
    docs.into_iter()
        .flat_map(|(name, xml)| {
            validate_metadictionary(&xml)
                .unwrap_or_else(|e| panic!("{name}: {e}"))
                .into_iter()
                .map(move |v| format!("{name}: {v}"))
        })
        .collect()
}

#[test]
fn java_metadictionaries_conform() {
    let dicts = java_metadictionaries();
    let errs = violations(dicts.iter().map(|(n, x)| (n.as_str(), x.clone())));
    assert!(errs.is_empty(), "{errs:#?}");
}

/// A metadictionary read and written again by this crate still conforms.
#[test]
fn written_metadictionaries_conform() {
    let dicts = java_metadictionaries();
    let errs = violations(dicts.iter().map(|(n, x)| {
        let dict = MetaDictionary::from_xml(x.as_bytes()).unwrap();
        let out = String::from_utf8(dict.to_xml().unwrap()).unwrap();
        (n.as_str(), out)
    }));
    assert!(errs.is_empty(), "{errs:#?}");
}

/// The metadictionary written from the SMPTE registers, as
/// `XMLRegistersToDict` writes it, has two known violations and no other:
///
/// - its SchemeID is empty, which is not an AUID. Its SchemeURI is empty
///   too; ST 2001-1a types it `xs:anyURI`, which allows that, so only the
///   SchemeID shows. The registers hold definitions of several namespaces,
///   and one metadictionary has one SchemeID and SchemeURI.
/// - `UInt48` is an integer type of 6 bytes, and ST 2001-1a allows sizes 1,
///   2, 4 and 8 only.
#[test]
fn register_metadictionary_has_known_violations_only() {
    let r = |n: &str| fs::read(resources().join("registers").join(n)).unwrap();
    let (e, g, t) = (r("Elements.xml"), r("Groups.xml"), r("Types.xml"));
    let dict = import_registers(&[&e, &g, &t]).unwrap();
    let xml = String::from_utf8(dict.to_xml().unwrap()).unwrap();
    let errs = validate_metadictionary(&xml).unwrap();

    let scheme_id = errs
        .iter()
        .filter(|e| e.contains("Value '' does not match pattern 'urn:smpte:ul:"))
        .count();
    let size = errs
        .iter()
        .filter(|e| e.contains("'6' is not one of the allowed values"))
        .count();
    assert_eq!((scheme_id, size, errs.len()), (1, 1, 2), "{errs:#?}");
    assert!(xml.contains("<SchemeID></SchemeID>"));
    assert!(xml.contains("<SchemeURI></SchemeURI>"));
    assert!(xml.contains("<Symbol>UInt48</Symbol>"));
}
