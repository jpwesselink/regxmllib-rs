use thiserror::Error;

use smpte_types::Auid;

/// Error from building RegXML or an XML Schema.
#[derive(Debug, Error)]
pub enum FragmentError {
    /// A set with an unknown key. Not returned at present: an unknown set is
    /// reported as [`EventCode::UnknownGroup`](crate::EventCode::UnknownGroup).
    #[error("unknown group: {0}")]
    UnknownGroup(Auid),
    /// A property with an unknown key. Not returned at present: an unknown
    /// property is reported as [`EventCode::UnknownProperty`](crate::EventCode::UnknownProperty).
    #[error("unknown property: {0}")]
    UnknownProperty(Auid),
    /// Reading the MXF structure failed.
    #[error("MXF error: {0}")]
    Mxf(#[from] smpte_mxf::MxfError),
    /// Writing the XML failed.
    #[error("XML write error: {0}")]
    Xml(String),
    /// The event handler stopped the conversion; the value is the reason of
    /// the last event.
    #[error("fatal event: {0}")]
    Fatal(String),
    /// A type this crate cannot convert. Not returned at present.
    #[error("unsupported type variant: {0}")]
    UnsupportedType(String),
}
