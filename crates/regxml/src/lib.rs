#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

/// [`FragmentError`].
pub mod error;
/// Events reported during a conversion, and their handler.
pub mod event;
/// [`FragmentBuilder`]: the data mapping rules of ST 2001-1 §8.
pub mod fragment;
/// [`MxfFragmentBuilder`]: from an MXF file to a RegXML document.
pub mod mxf_fragment;
pub mod schema;

pub use error::FragmentError;
pub use event::{EventCode, EventHandler, EventSeverity, FragmentEvent};
pub use fragment::{AuidNamer, FragmentBuilder};
pub use mxf_fragment::{
    MxfFragmentBuilder, MxfFragmentError, MxfFragmentOptions, PartitionTarget, RootMode,
};
pub use schema::{
    include_schema, schema_file_name, SchemaDocument, XmlSchemaBuilder, BASELINE_SCHEMA,
    BASELINE_SCHEMA_FILE, INCLUDE_SCHEMA_FILE, METADICT_SCHEMA, METADICT_SCHEMA_FILE,
};
