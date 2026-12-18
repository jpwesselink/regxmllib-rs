//! The event codes of the `regxml` crate, for the event codes reference
//! page: name, severity, which builder raises it, and its doc comment.
//!
//! The list of codes is checked by the compiler (`exhaustive` below) and
//! against the source of `crates/regxml/src/event.rs` (the tests), so a code
//! added to the crate fails the build of this task until it is listed here.

use std::fs;
use std::path::{Path, PathBuf};

use regxml::{EventCode, EventSeverity};
use serde_json::{json, Value};

/// Every event code, in the order of the enum.
pub(crate) const ALL: [EventCode; 22] = [
    EventCode::UnknownGroup,
    EventCode::UnknownProperty,
    EventCode::VersionByteMismatch,
    EventCode::UnexpectedDefinition,
    EventCode::CircularStrongReference,
    EventCode::UnexpectedByteOrder,
    EventCode::UnknownType,
    EventCode::MissingUnique,
    EventCode::MissingPrimaryPackage,
    EventCode::ValueLengthMismatch,
    EventCode::UnsupportedCharType,
    EventCode::UnsupportedEnumType,
    EventCode::UnknownEnumValue,
    EventCode::InvalidIdau,
    EventCode::InvalidIntegerValue,
    EventCode::UnsupportedStringType,
    EventCode::InvalidStrongReferenceType,
    EventCode::StrongReferenceNotFound,
    EventCode::MissingRootObject,
    EventCode::MissingPartitionPack,
    EventCode::MissingPrimerPack,
    EventCode::MalformedSet,
];

/// Does not compile when a code is added to `EventCode` and not here.
#[allow(dead_code)]
fn exhaustive(code: EventCode) {
    match code {
        EventCode::UnknownGroup
        | EventCode::UnknownProperty
        | EventCode::VersionByteMismatch
        | EventCode::UnexpectedDefinition
        | EventCode::CircularStrongReference
        | EventCode::UnexpectedByteOrder
        | EventCode::UnknownType
        | EventCode::MissingUnique
        | EventCode::MissingPrimaryPackage
        | EventCode::ValueLengthMismatch
        | EventCode::UnsupportedCharType
        | EventCode::UnsupportedEnumType
        | EventCode::UnknownEnumValue
        | EventCode::InvalidIdau
        | EventCode::InvalidIntegerValue
        | EventCode::UnsupportedStringType
        | EventCode::InvalidStrongReferenceType
        | EventCode::StrongReferenceNotFound
        | EventCode::MissingRootObject
        | EventCode::MissingPartitionPack
        | EventCode::MissingPrimerPack
        | EventCode::MalformedSet => {}
    }
}

fn src_dir() -> PathBuf {
    crate::root().join("crates/regxml/src")
}

/// The variants of `enum <name>` in `event.rs`, each with its doc comment
/// (the `///` lines above it, joined into one paragraph).
pub(crate) fn variants_in_source(name: &str) -> Vec<(String, String)> {
    let path = src_dir().join("event.rs");
    let src = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let start = src
        .find(&format!("pub enum {name} {{"))
        .unwrap_or_else(|| panic!("no `pub enum {name}` in {}", path.display()));
    let body = &src[start..];
    let body = &body[body.find('{').unwrap() + 1..body.find('}').unwrap()];

    let mut out = Vec::new();
    let mut doc: Vec<String> = Vec::new();
    for line in body.lines().map(str::trim) {
        if let Some(d) = line.strip_prefix("///") {
            doc.push(d.trim().to_owned());
        } else if line.starts_with("#[") || line.is_empty() || line.starts_with("//") {
            continue;
        } else {
            let ident: String = line
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !ident.is_empty() {
                out.push((ident, paragraph(&doc)));
            }
            doc.clear();
        }
    }
    out
}

/// Doc comment lines as one paragraph: the lines up to the first blank
/// one, with intra-doc link brackets taken off (`[`X`]` becomes `X`).
fn paragraph(lines: &[String]) -> String {
    let text = lines
        .iter()
        .take_while(|l| !l.is_empty())
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '[' if chars.peek() == Some(&'`') => {}
            ']' if out.ends_with('`') => {
                // `[`X`](path)` or `[`X`]`: drop the link target too.
                if chars.peek() == Some(&'(') {
                    for c in chars.by_ref() {
                        if c == ')' {
                            break;
                        }
                    }
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// The source files of the crate that raise `code`, outside test modules:
/// everything before a file's first `#[cfg(test)]`.
fn raised_in(code: &str) -> Vec<String> {
    let needle = format!("EventCode::{code}");
    let mut files = Vec::new();
    for path in rust_files(&src_dir()) {
        if path.file_name().is_some_and(|n| n == "event.rs") {
            continue;
        }
        let src = fs::read_to_string(&path).expect("read source");
        let src = src.split("#[cfg(test)]").next().unwrap_or_default();
        // Code only: a comment that links to a code does not raise it.
        let src: String = src
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        let found = src.match_indices(&needle).any(|(i, _)| {
            !src[i + needle.len()..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
        });
        if found {
            files.push(path.file_name().unwrap().to_string_lossy().into_owned());
        }
    }
    files.sort();
    files
}

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).expect("read dir") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            out.extend(rust_files(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    out
}

/// The public type that raises events from `file`.
fn builder_of(file: &str) -> &'static str {
    match file {
        "fragment.rs" => "FragmentBuilder",
        "mxf_fragment.rs" => "MxfFragmentBuilder",
        "schema.rs" => "XmlSchemaBuilder",
        other => panic!("events raised in {other}: name its builder in xtask/src/events.rs"),
    }
}

pub(crate) fn severity_name(s: EventSeverity) -> &'static str {
    match s {
        EventSeverity::Info => "Info",
        EventSeverity::Warn => "Warn",
        EventSeverity::Error => "Error",
        EventSeverity::Fatal => "Fatal",
    }
}

pub(crate) fn json() -> Value {
    let docs: std::collections::HashMap<String, String> =
        variants_in_source("EventCode").into_iter().collect();
    let severity_docs: std::collections::HashMap<String, String> =
        variants_in_source("EventSeverity").into_iter().collect();
    let codes: Vec<Value> = ALL
        .iter()
        .map(|code| {
            let name = format!("{code:?}");
            let raised_by: Vec<&str> = raised_in(&name).iter().map(|f| builder_of(f)).collect();
            json!({
                "code": name,
                "severity": severity_name(code.severity()),
                "raisedBy": raised_by,
                "doc": docs.get(&name).cloned().unwrap_or_default(),
            })
        })
        .collect();
    let severities: Vec<Value> = [
        EventSeverity::Info,
        EventSeverity::Warn,
        EventSeverity::Error,
        EventSeverity::Fatal,
    ]
    .iter()
    .map(|s| {
        let name = severity_name(*s);
        json!({
            "severity": name,
            "doc": severity_docs.get(name).cloned().unwrap_or_default(),
        })
    })
    .collect();
    json!({ "codes": codes, "severities": severities })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_in_the_source_is_listed() {
        let source: Vec<String> = variants_in_source("EventCode")
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        let listed: Vec<String> = ALL.iter().map(|c| format!("{c:?}")).collect();
        assert_eq!(source, listed, "update ALL in xtask/src/events.rs");
    }

    #[test]
    fn every_severity_in_the_source_is_known() {
        let source: Vec<String> = variants_in_source("EventSeverity")
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        assert_eq!(source, ["Info", "Warn", "Error", "Fatal"]);
    }

    #[test]
    fn raised_codes_are_found() {
        // Raised by the fragment builder, and by the schema builder.
        assert_eq!(raised_in("UnknownGroup"), ["fragment.rs"]);
        assert!(raised_in("UnknownType").contains(&"schema.rs".to_owned()));
        // A prefix of another code does not count.
        assert!(!raised_in("UnknownTyp").contains(&"fragment.rs".to_owned()));
    }

    #[test]
    fn json_lists_every_code_once() {
        let v = json();
        let codes = v["codes"].as_array().unwrap();
        assert_eq!(codes.len(), ALL.len());
        let mut names: Vec<&str> = codes.iter().map(|c| c["code"].as_str().unwrap()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), ALL.len());
    }

    #[test]
    fn doc_paragraph_drops_link_brackets() {
        let lines = vec![
            "Raised by [`FragmentBuilder`](crate::FragmentBuilder) and [`Foo`].".to_owned(),
            String::new(),
            "Second paragraph.".to_owned(),
        ];
        assert_eq!(paragraph(&lines), "Raised by `FragmentBuilder` and `Foo`.");
    }

    #[test]
    fn events_page_renders_the_generated_table() {
        let page = fs::read_to_string(crate::root().join("docs/content/reference/events.mdx"))
            .expect("docs/content/reference/events.mdx");
        assert!(
            page.contains("<EventCodeTable"),
            "events.mdx must render the generated table"
        );
    }
}
