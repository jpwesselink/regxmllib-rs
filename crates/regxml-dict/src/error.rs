use thiserror::Error;

/// Error from reading or writing registers and metadictionaries.
#[derive(Debug, Error)]
pub enum DictError {
    /// The XML is not well formed or not UTF-8, or a value in it is malformed.
    #[error("XML parse error: {0}")]
    Xml(String),
    /// A definition that is already there. No function of this crate returns
    /// it at present: a later definition replaces an earlier one.
    #[error("duplicate definition: {0}")]
    DuplicateDefinition(String),
    /// A metadictionary definition lacks a required element: its name, then
    /// the definition it is missing from.
    #[error("missing required field '{0}' in entry '{1}'")]
    MissingField(&'static str, String),
    /// A type kind this crate does not know. No function of this crate returns
    /// it at present: unknown type kinds are skipped.
    #[error("unknown TypeKind '{0}'")]
    UnknownTypeKind(String),
    /// An I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
