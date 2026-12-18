//! The metadictionary schemas of SMPTE ST 2001-1 and validation against
//! them.
//!
//! [`METADICT_SCHEMA`] is document element ST 2001-1a, the metadictionary
//! schema of Annex A, which baseline and extension metadictionaries must
//! follow. It has no target namespace of its own. [`BASELINE_METADICT_SCHEMA`]
//! is document element ST 2001-1b (Annex B), which includes it in the
//! namespace of metadictionary files,
//! `http://www.smpte-ra.org/schemas/2001-1b/2013/metadict`. Both are the files
//! SMPTE publishes, unchanged.
//!
//! [`validate_metadictionary`] checks a metadictionary document against
//! them.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::DictError;

/// Document element ST 2001-1a: the metadictionary schema (ST 2001-1
/// Annex A), without a target namespace.
pub const METADICT_SCHEMA: &str = include_str!("../schemas/st2001-1a-2013.xsd");

/// File name of [`METADICT_SCHEMA`], as SMPTE publishes it. Schemas that
/// include it refer to it by this name.
pub const METADICT_SCHEMA_FILE: &str = "st2001-1a-2013.xsd";

/// Document element ST 2001-1b: the schema of baseline metadictionaries
/// (ST 2001-1 Annex B), which includes [`METADICT_SCHEMA`] in the
/// metadictionary namespace and adds the `Baseline` element.
pub const BASELINE_METADICT_SCHEMA: &str = include_str!("../schemas/st2001-1b-2013.xsd");

/// File name of [`BASELINE_METADICT_SCHEMA`], as SMPTE publishes it.
pub const BASELINE_METADICT_SCHEMA_FILE: &str = "st2001-1b-2013.xsd";

/// Check a metadictionary document (an `Extension` or `Baseline` element
/// in the metadictionary namespace) against document elements ST 2001-1a
/// and ST 2001-1b.
///
/// Returns the violations found, each as a message with its line where
/// known; none if the document conforms. Fails if `xml` is not well-formed
/// XML or the schemas cannot be loaded.
pub fn validate_metadictionary(xml: &str) -> Result<Vec<String>, DictError> {
    let validator = validator()
        .as_ref()
        .map_err(|e| DictError::Xml(e.clone()))?;
    let doc = uppsala::parse(xml).map_err(|e| DictError::Xml(e.to_string()))?;
    Ok(validator
        .validate(&doc)
        .into_iter()
        .map(|e| match e.line {
            Some(line) => format!("line {line}: {}", e.message),
            None => e.message,
        })
        .collect())
}

/// The validator of ST 2001-1b (with ST 2001-1a), built once.
///
/// The schema loader reads an included schema from a file only, so both
/// files are written to a directory of their own under the temporary
/// directory, loaded, and removed.
fn validator() -> &'static Result<uppsala::XsdValidator, String> {
    static V: OnceLock<Result<uppsala::XsdValidator, String>> = OnceLock::new();
    V.get_or_init(|| {
        let dir = scratch_dir();
        let result = load(&dir);
        // Nothing depends on the files once the schemas are loaded.
        let _ = std::fs::remove_dir_all(&dir);
        result
    })
}

fn scratch_dir() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!(
        "regxml-dict-schemas-{}-{nanos}",
        std::process::id()
    ))
}

fn load(dir: &Path) -> Result<uppsala::XsdValidator, String> {
    let io = |e: std::io::Error| format!("writing the metadictionary schemas to {dir:?}: {e}");
    std::fs::create_dir_all(dir).map_err(io)?;
    std::fs::write(dir.join(METADICT_SCHEMA_FILE), METADICT_SCHEMA).map_err(io)?;
    let main = dir.join(BASELINE_METADICT_SCHEMA_FILE);
    std::fs::write(&main, BASELINE_METADICT_SCHEMA).map_err(io)?;
    let schema = uppsala::parse(BASELINE_METADICT_SCHEMA).map_err(|e| e.to_string())?;
    uppsala::XsdValidator::from_schema_with_base_path(&schema, Some(&main))
        .map_err(|e| format!("loading the metadictionary schemas: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NS: &str = "http://www.smpte-ra.org/schemas/2001-1b/2013/metadict";

    fn extension(scheme_id: &str, defs: &str) -> String {
        format!(
            r#"<Extension xmlns="{NS}"><SchemeID>{scheme_id}</SchemeID><SchemeURI>http://example.com/x</SchemeURI><MetaDefinitions>{defs}</MetaDefinitions></Extension>"#
        )
    }

    const CLASS: &str = "<ClassDefinition><Identification>urn:uuid:6207cf79-cbf2-4fdf-911d-43ac6a02fbc3</Identification><Symbol>Thing</Symbol><Name>Thing</Name><IsConcrete>true</IsConcrete></ClassDefinition>";

    #[test]
    fn a_conforming_metadictionary_has_no_violations() {
        let xml = extension("urn:uuid:3c1f888d-e658-5f03-7fe0-c96d7c354c75", CLASS);
        assert_eq!(validate_metadictionary(&xml).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn an_empty_scheme_id_is_a_violation() {
        let errs = validate_metadictionary(&extension("", CLASS)).unwrap();
        assert_eq!(errs.len(), 1, "{errs:?}");
        assert!(errs[0].contains("does not match pattern"), "{errs:?}");
    }

    #[test]
    fn a_type_definition_needs_a_name() {
        let ty = "<TypeDefinitionOpaque><Identification>urn:uuid:6207cf79-cbf2-4fdf-911d-43ac6a02fbc4</Identification><Symbol>Blob</Symbol></TypeDefinitionOpaque>";
        let xml = extension("urn:uuid:3c1f888d-e658-5f03-7fe0-c96d7c354c75", ty);
        let errs = validate_metadictionary(&xml).unwrap();
        assert_eq!(errs.len(), 1, "{errs:?}");
        assert!(errs[0].contains("Name"), "{errs:?}");
    }

    /// The xs:unique constraints of ST 2001-1a (unique symbols,
    /// identifications, enumeration names and values) select their
    /// elements with unprefixed XPath names, which mean names in no
    /// namespace. Included into the metadictionary namespace, as
    /// ST 2001-1b does, they find nothing, so duplicates pass.
    #[test]
    fn unique_constraints_do_not_reach_namespaced_documents() {
        let other = CLASS.replace("43ac6a02fbc3", "43ac6a02fbc5");
        let xml = extension(
            "urn:uuid:3c1f888d-e658-5f03-7fe0-c96d7c354c75",
            &format!("{CLASS}{other}"),
        );
        assert_eq!(validate_metadictionary(&xml).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn a_document_that_is_not_xml_is_an_error() {
        assert!(validate_metadictionary("<Extension").is_err());
    }
}
