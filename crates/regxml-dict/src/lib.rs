#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

/// Class, property and type definitions (ST 2001-1 §6.1).
pub mod definition;
/// [`DictError`].
pub mod error;
pub mod importer;
pub mod labels;
/// [`MetaDictionary`] and [`MetaDictionaryCollection`].
pub mod meta_dictionary;
/// The [`DefinitionResolver`] trait.
pub mod resolver;
pub mod schema;

pub use definition::{ClassDefinition, Definition, PropertyDefinition, TypeDefinition};
pub use error::DictError;
pub use labels::LabelsRegister;
pub use meta_dictionary::{MetaDictionary, MetaDictionaryCollection};
pub use resolver::DefinitionResolver;
