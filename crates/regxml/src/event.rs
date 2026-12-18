/// Severity level of a fragment builder event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventSeverity {
    /// Informational; the output is complete.
    Info,
    /// Something unusual that does not change the output.
    Warn,
    /// A value or reference could not be converted.
    Error,
    /// The conversion cannot go on.
    Fatal,
}

/// Identifies the type of anomaly detected during fragment building: the
/// codes of Java regxmllib's FragmentBuilder and MXFFragmentBuilder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventCode {
    /// A set whose key no class definition has; it is left out.
    UnknownGroup,
    /// A property that no definition has; its key and value go in a comment.
    UnknownProperty,
    /// A set or property key whose version byte differs from the definition's.
    VersionByteMismatch,
    /// A definition of the wrong kind where a class, property or type was
    /// expected. Not reported by this crate at present.
    UnexpectedDefinition,
    /// A strong reference to an object that is already being written.
    CircularStrongReference,
    /// A `ByteOrder` property that says little-endian, which MXF does not use.
    UnexpectedByteOrder,
    /// A property whose type no definition has.
    UnknownType,
    /// A weak reference target without a unique identifier property. Not
    /// reported by this crate at present.
    MissingUnique,
    /// The package that `PrimaryPackage` points to is not in the file.
    MissingPrimaryPackage,
    /// A value whose length does not fit its type.
    ValueLengthMismatch,
    /// A character type this crate cannot decode. Not reported by this crate
    /// at present.
    UnsupportedCharType,
    /// An enumeration whose element type is not an integer type.
    UnsupportedEnumType,
    /// An enumeration value that the definition does not list.
    UnknownEnumValue,
    /// An Indirect value whose type is not a valid IDAU.
    InvalidIdau,
    /// An integer value that cannot be read. Not reported by this crate at
    /// present.
    InvalidIntegerValue,
    /// A string type this crate cannot decode. Not reported by this crate at
    /// present.
    UnsupportedStringType,
    /// A strong reference type whose target is not a class. Not reported by
    /// this crate at present.
    InvalidStrongReferenceType,
    /// A strong reference to an object that is not in the partition.
    StrongReferenceNotFound,
    /// No Preface (or essence descriptor) to start from. Not reported as an
    /// event by this crate at present; it is an error of
    /// [`MxfFragmentBuilder`](crate::MxfFragmentBuilder) instead.
    MissingRootObject,
    /// No partition pack. Not reported as an event by this crate at present;
    /// it is an error of [`MxfFragmentBuilder`](crate::MxfFragmentBuilder)
    /// instead.
    MissingPartitionPack,
    /// No primer pack. Not reported as an event by this crate at present; it
    /// is an error of [`MxfFragmentBuilder`](crate::MxfFragmentBuilder)
    /// instead.
    MissingPrimerPack,
    /// A local set that cannot be parsed. Not reported by this crate at
    /// present.
    MalformedSet,
}

impl EventCode {
    /// The severity Java regxmllib gives the code.
    pub fn severity(self) -> EventSeverity {
        match self {
            EventCode::UnknownGroup | EventCode::UnknownProperty => EventSeverity::Info,
            EventCode::VersionByteMismatch => EventSeverity::Warn,
            EventCode::MissingRootObject
            | EventCode::MissingPartitionPack
            | EventCode::MissingPrimerPack => EventSeverity::Fatal,
            _ => EventSeverity::Error,
        }
    }
}

/// An event emitted by [`super::FragmentBuilder`] during processing.
#[derive(Debug, Clone)]
pub struct FragmentEvent {
    /// What happened.
    pub code: EventCode,
    /// How bad it is; [`EventCode::severity`] of `code`.
    pub severity: EventSeverity,
    /// A description of what happened.
    pub reason: String,
    /// Where it happened, such as `Group Preface` or `Property ByteOrder`;
    /// may be empty.
    pub location: String,
}

/// Decision returned by an event handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventHandlerDecision {
    /// Go on with the conversion.
    Continue,
    /// Stop; the builder returns [`FragmentError::Fatal`](crate::FragmentError::Fatal).
    Abort,
}

/// Callback interface for fragment builder events.
pub trait EventHandler: Send + Sync {
    /// Called for each event, in the order they happen.
    fn handle(&mut self, event: &FragmentEvent) -> EventHandlerDecision;
}
