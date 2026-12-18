//! XML Schema tests: the schemas generated from the SMPTE registers in
//! `resources/registers/` must accept the golden RegXML files in
//! `resources/test-regxml/`, and reject documents that break them.
//!
//! Validation is done with `uppsala`, an XSD validator independent of the
//! generator.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regxmllib_cli::run_gen_dict_xsd;
use uppsala::XsdValidator;

fn resources() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources")
}

/// The schemas of the dictionaries in `resources/{source}`, generated into
/// a directory of the test target, and loaded from `include.xsd`.
fn load(source: &str) -> XsdValidator {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("xml_schema_{source}"));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("clearing the schema directory");
    }
    std::fs::create_dir_all(&dir).expect("creating the schema directory");
    run_gen_dict_xsd(&[resources().join(source)], &dir).expect("generating schemas");

    let include = dir.join("include.xsd");
    let text = std::fs::read_to_string(&include).expect("reading include.xsd");
    let doc = uppsala::parse(&text).expect("include.xsd is well-formed");
    XsdValidator::from_schema_with_base_path(&doc, Some(&include))
        .unwrap_or_else(|e| panic!("the schemas of {source} do not load: {e}"))
}

/// The schemas of the SMPTE registers, split by namespace.
fn validator() -> &'static XsdValidator {
    static V: OnceLock<XsdValidator> = OnceLock::new();
    V.get_or_init(|| load("registers"))
}

/// The schemas of the metadictionaries Java regxmllib generated.
fn metadict_validator() -> &'static XsdValidator {
    static V: OnceLock<XsdValidator> = OnceLock::new();
    V.get_or_init(|| load("regxml-dicts"))
}

fn errors_with(v: &XsdValidator, xml: &str) -> Vec<String> {
    let doc = uppsala::parse(xml).expect("well-formed XML");
    v.validate(&doc).iter().map(|e| e.to_string()).collect()
}

/// The validation errors of `xml` against the schemas of the registers.
fn errors(xml: &str) -> Vec<String> {
    errors_with(validator(), xml)
}

fn golden(name: &str) -> String {
    std::fs::read_to_string(resources().join("test-regxml").join(name)).expect("reading golden")
}

/// The errors of each golden file must be the ones listed; most have none.
///
/// One golden is not valid, and the schema is right about it:
///
/// - `indirect.xml` has twelve TaggedValueDefinition objects without
///   TaggedValueParentProperties, which the Groups register marks as
///   required (IsOptional false). The MXF file lacks the property.
#[test]
fn goldens_validate() {
    check_goldens(validator());
}

/// The same, with the schemas of the metadictionaries in
/// `resources/regxml-dicts/` (one file per namespace already).
#[test]
fn goldens_validate_with_metadictionaries() {
    check_goldens(metadict_validator());
}

fn check_goldens(v: &XsdValidator) {
    let expected = |name: &str| -> Vec<&'static str> {
        match name {
            "indirect.xml" => vec!["element 'TaggedValueParentProperties'"; 12],
            _ => vec![],
        }
    };
    let mut names: Vec<_> = std::fs::read_dir(resources().join("test-regxml"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".xml"))
        .collect();
    names.sort();
    assert_eq!(names.len(), 8, "golden files: {names:?}");

    let mut wrong = Vec::new();
    for name in &names {
        let errs = errors_with(v, &golden(name));
        let want = expected(name);
        let as_expected =
            errs.len() == want.len() && errs.iter().zip(&want).all(|(e, w)| e.contains(w));
        if !as_expected {
            wrong.push(format!("{name}: {errs:#?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "unexpected validation results:\n{}",
        wrong.join("\n")
    );
}

/// `video1.xml` with `from` replaced by `to` (which must occur).
fn video1_with(from: &str, to: &str) -> String {
    let xml = golden("video1.xml");
    assert!(xml.contains(from), "{from:?} not in video1.xml");
    xml.replacen(from, to, 1)
}

#[test]
fn rejects_a_non_integer_in_an_integer_property() {
    let xml = video1_with("<r1:TrackID>2</r1:TrackID>", "<r1:TrackID>two</r1:TrackID>");
    assert!(!errors(&xml).is_empty());
    // 0x… is the other form an integer may take (rule 6.6).
    let xml = video1_with("<r1:TrackID>2</r1:TrackID>", "<r1:TrackID>0x2</r1:TrackID>");
    assert_eq!(errors(&xml), Vec::<String>::new());
}

#[test]
fn rejects_an_integer_out_of_range() {
    // TrackID is a UInt32.
    let xml = video1_with(
        "<r1:TrackID>2</r1:TrackID>",
        "<r1:TrackID>4294967296</r1:TrackID>",
    );
    assert!(!errors(&xml).is_empty());
}

#[test]
fn rejects_an_unknown_element() {
    let xml = video1_with(
        "<r1:TrackName>Picture</r1:TrackName>",
        "<r1:TrackTitle>Picture</r1:TrackTitle>",
    );
    assert!(!errors(&xml).is_empty());
}

#[test]
fn rejects_a_property_of_another_class() {
    // PackageID is a property of packages, not of tracks.
    let xml = video1_with(
        "<r1:TrackName>Picture</r1:TrackName>",
        "<r1:TrackName>Picture</r1:TrackName><r1:PackageID>urn:smpte:umid:060a2b34.01010105.01010f20.13000000.56170a82.41c044cc.11d9568c.47d46263</r1:PackageID>",
    );
    assert!(!errors(&xml).is_empty());
}

#[test]
fn rejects_a_missing_required_property() {
    // ComponentDataDefinition is required of a component.
    let xml = video1_with(
        "<r1:ComponentDataDefinition>urn:smpte:ul:060e2b34.04010101.01030202.01000000</r1:ComponentDataDefinition>",
        "",
    );
    assert!(!errors(&xml).is_empty());
}

#[test]
fn rejects_a_malformed_value() {
    let xml = video1_with(
        "<r1:EditRate>24000/1001</r1:EditRate>",
        "<r1:EditRate>24000:1001</r1:EditRate>",
    );
    assert!(!errors(&xml).is_empty());
    let xml = video1_with(
        "urn:uuid:14d51d6b-c05d-4f06-727e-3dd49c8b2024",
        "urn:uuid:14d51d6b",
    );
    assert!(!errors(&xml).is_empty());
}

#[test]
fn rejects_a_package_without_uid() {
    // reg:uid is required of a package: PackageID is its unique
    // identifier and is required.
    let xml = video1_with(
        r#"<r0:SourcePackage r2:uid="urn:smpte:umid:060a2b34.01010105.01010f20.13000000.56170a82.41c044cc.11d9568c.47d46263">"#,
        "<r0:SourcePackage>",
    );
    assert!(!errors(&xml).is_empty());
}

#[test]
fn rejects_an_abstract_class() {
    // Component is abstract: a Sequence holds concrete components only.
    let xml = video1_with("<r0:SourceClip>", "<r0:Component>").replacen(
        "</r0:SourceClip>",
        "</r0:Component>",
        1,
    );
    assert!(!errors(&xml).is_empty());
}

const TYPES_NS: &str = "http://www.smpte-ra.org/reg/2003/2012";

/// A rename of a string type (ISO639 renames ISO7) holds text.
#[test]
fn renamed_string_type_holds_text() {
    let doc = format!(r#"<r:ISO639 xmlns:r="{TYPES_NS}">eng</r:ISO639>"#);
    assert_eq!(errors(&doc), Vec::<String>::new());
}

/// Rule 1 includes the metadictionary schema (ST 2001-1a) in the baseline
/// namespace, so an extension metadictionary can be written as a
/// `reg:Extension` element. A Java metadictionary moved into the baseline
/// namespace validates; without its SchemeID it does not.
#[test]
fn baseline_namespace_holds_extension_metadictionaries() {
    let dict =
        std::fs::read_to_string(resources().join("regxml-dicts/www-loc-gov-avconservation.xml"))
            .expect("reading the metadictionary");
    let ext = dict.replace(
        "http://www.smpte-ra.org/schemas/2001-1b/2013/metadict",
        regxml::fragment::REGXML_NS,
    );
    assert_ne!(ext, dict);
    assert_eq!(errors(&ext), Vec::<String>::new());

    let start = ext.find("<SchemeID>").unwrap();
    let end = ext.find("</SchemeID>").unwrap() + "</SchemeID>".len();
    let without = format!("{}{}", &ext[..start], &ext[end..]);
    assert!(!errors(&without).is_empty());
}

/// Rule 6.5: an Indirect value is not validated, but needs reg:actualType.
#[test]
fn indirect_needs_actual_type() {
    let xml = golden("indirect.xml");
    let from = r#"<r1:IndirectValue r3:actualType="UTF16String">"#;
    assert!(xml.contains(from));
    let without = xml.replacen(from, "<r1:IndirectValue>", 1);
    let new: Vec<_> = errors(&without)
        .into_iter()
        .filter(|e| !e.contains("TaggedValueParentProperties"))
        .collect();
    assert_eq!(new.len(), 1, "{new:?}");
    assert!(new[0].contains("actualType"), "{new:?}");
}
