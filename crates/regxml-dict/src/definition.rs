use smpte_types::Auid;

// ── Class Definition ────────────────────────────────────────────────────────

/// A class definition (ST 2001-1 §6.1.2): a kind of object, such as a
/// header metadata set.
#[derive(Debug, Clone)]
pub struct ClassDefinition {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// The class this one extends, if any.
    pub parent_class: Option<Auid>,
    /// False if the class is abstract: no object is of this class itself,
    /// only of a subclass.
    pub is_concrete: bool,
}

// ── Property Definition ─────────────────────────────────────────────────────

/// A property definition (ST 2001-1 §6.1.3): a property that objects of a
/// class have.
#[derive(Debug, Clone)]
pub struct PropertyDefinition {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// The class the property belongs to.
    pub member_of: Auid,
    /// The type of the property's values.
    pub property_type: Auid,
    /// True if an object may leave the property out.
    pub is_optional: bool,
    /// True if the property is the unique identifier of its objects, the
    /// target of weak references.
    pub is_unique_identifier: bool,
    /// The local tag of the property, or 0 if it has none (dynamic tags
    /// come from the primer pack).
    pub local_identification: u16,
}

// ── Type Definitions ────────────────────────────────────────────────────────

/// Character type (ST 2001-1 §6.1.5): a single Unicode character.
#[derive(Debug, Clone)]
pub struct CharacterTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
}
/// One value of an enumeration or extendible enumeration.
#[derive(Debug, Clone)]
pub struct EnumerationElement {
    /// The name of the value.
    pub name: String,
    /// The integer value. The values of an extendible enumeration are AUIDs,
    /// which this field cannot hold; for those it is 0.
    pub value: i64,
}
/// Enumeration type (ST 2001-1 §6.1.6): one of a set of named integer values.
#[derive(Debug, Clone)]
pub struct EnumerationTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// The underlying integer type.
    pub element_type: Auid,
    /// The named values.
    pub elements: Vec<EnumerationElement>,
}
/// Extendible enumeration type (ST 2001-1 §6.1.7): one of an extendible set
/// of AUID values.
#[derive(Debug, Clone)]
pub struct ExtEnumTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// Named values, if the definition lists any. The SMPTE registers do
    /// not: the values of an extendible enumeration are labels in the
    /// Labels register.
    pub elements: Vec<EnumerationElement>,
}
/// Fixed array type (ST 2001-1 §6.1.8): a fixed number of values of the
/// element type, in order.
#[derive(Debug, Clone)]
pub struct FixedArrayTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// The type of the elements.
    pub element_type: Auid,
    /// The number of elements.
    pub element_count: u32,
}
/// Floating-point type. Not one of the type kinds of ST 2001-1 §6.1; the
/// SMPTE Types register has it (TypeKind `Float`).
#[derive(Debug, Clone)]
pub struct FloatTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// Size of a value in bytes: 2, 4 or 8.
    pub size: u8,
}
/// Indirect type (ST 2001-1 §6.1.9): each value carries its own type.
#[derive(Debug, Clone)]
pub struct IndirectTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
}
/// Integer type (ST 2001-1 §6.1.10).
#[derive(Debug, Clone)]
pub struct IntegerTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// Size of a value in bytes. ST 2001-1 allows 1, 2, 4 and 8; the
    /// registers also have other sizes, such as 6 for `UInt48`.
    pub size: u8,
    /// True if the integer is signed.
    pub is_signed: bool,
}
/// Lens serial float type. Not one of the type kinds of ST 2001-1 §6.1;
/// the SMPTE Types register has it (TypeKind `LensSerialFloat`).
#[derive(Debug, Clone)]
pub struct LensSerialFloatTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
}
/// Opaque type (ST 2001-1 §6.1.11): each value carries its own type, which
/// the reader may not know.
#[derive(Debug, Clone)]
pub struct OpaqueTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
}
/// One field of a record type.
#[derive(Debug, Clone)]
pub struct RecordMember {
    /// The name of the field.
    pub name: String,
    /// The type of the field.
    pub field_type: Auid,
}
/// Record type (ST 2001-1 §6.1.12): an ordered set of named, typed fields.
#[derive(Debug, Clone)]
pub struct RecordTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// The fields, in order.
    pub members: Vec<RecordMember>,
}
/// Rename type (ST 2001-1 §6.1.13): the same representation as another type,
/// with a different meaning.
#[derive(Debug, Clone)]
pub struct RenameTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// The underlying type.
    pub renamed_type: Auid,
}
/// Set type (ST 2001-1 §6.1.14): an unordered collection of unique values or
/// object references.
#[derive(Debug, Clone)]
pub struct SetTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// The type of the elements.
    pub element_type: Auid,
}
/// Stream type (ST 2001-1 §6.1.15): a varying number of bytes.
#[derive(Debug, Clone)]
pub struct StreamTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
}
/// String type (ST 2001-1 §6.1.16): a zero-terminated array of characters or
/// integers.
#[derive(Debug, Clone)]
pub struct StringTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// The character or integer type of the elements.
    pub element_type: Auid,
}
/// Strong object reference type (ST 2001-1 §6.1.17): the referencing
/// object owns the target.
#[derive(Debug, Clone)]
pub struct StrongReferenceTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// The class of the target; the target may also be of a subclass.
    pub referenced_type: Auid,
}
/// Variable array type (ST 2001-1 §6.1.18): a varying number of values of
/// the element type, in order.
#[derive(Debug, Clone)]
pub struct VariableArrayTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// The type of the elements.
    pub element_type: Auid,
}
/// Weak object reference type (ST 2001-1 §6.1.19): a reference to an
/// object by its unique identifier.
#[derive(Debug, Clone)]
pub struct WeakReferenceTypeDef {
    /// The AUID that identifies the definition.
    pub identification: Auid,
    /// The symbol: unique within the namespace (ST 2001-1 §6.1), and the
    /// local name of the definition's XML element.
    pub symbol: String,
    /// The namespace URI of the definition.
    pub namespace: String,
    /// The class of the target; the target may also be of a subclass.
    pub referenced_type: Auid,
    /// The properties from the root object to the strong reference set that
    /// holds the possible targets.
    pub target_set: Vec<Auid>,
}

/// A type definition: the 15 type kinds of ST 2001-1 §6.1.5–§6.1.19, plus
/// `Float` and `LensSerialFloat` from the SMPTE Types register.
#[derive(Debug, Clone)]
pub enum TypeDefinition {
    /// Character type.
    Character(CharacterTypeDef),
    /// Enumeration type.
    Enumeration(EnumerationTypeDef),
    /// Extendible enumeration type.
    ExtendibleEnumeration(ExtEnumTypeDef),
    /// Fixed array type.
    FixedArray(FixedArrayTypeDef),
    /// Floating-point type.
    Float(FloatTypeDef),
    /// Indirect type.
    Indirect(IndirectTypeDef),
    /// Integer type.
    Integer(IntegerTypeDef),
    /// Lens serial float type.
    LensSerialFloat(LensSerialFloatTypeDef),
    /// Opaque type.
    Opaque(OpaqueTypeDef),
    /// Record type.
    Record(RecordTypeDef),
    /// Rename type.
    Rename(RenameTypeDef),
    /// Set type.
    Set(SetTypeDef),
    /// Stream type.
    Stream(StreamTypeDef),
    /// String type.
    String(StringTypeDef),
    /// Strong object reference type.
    StrongReference(StrongReferenceTypeDef),
    /// Variable array type.
    VariableArray(VariableArrayTypeDef),
    /// Weak object reference type.
    WeakReference(WeakReferenceTypeDef),
}

// ── Top-level Definition ────────────────────────────────────────────────────

/// A class, property or type definition (ST 2001-1 §6.1).
#[derive(Debug, Clone)]
pub enum Definition {
    /// A class definition.
    Class(ClassDefinition),
    /// A property definition.
    Property(PropertyDefinition),
    /// A type definition.
    Type(TypeDefinition),
}

impl Definition {
    /// The AUID that identifies the definition.
    pub fn identification(&self) -> &Auid {
        match self {
            Definition::Class(d) => &d.identification,
            Definition::Property(d) => &d.identification,
            Definition::Type(td) => td.identification(),
        }
    }

    /// The symbol of the definition.
    pub fn symbol(&self) -> &str {
        match self {
            Definition::Class(d) => &d.symbol,
            Definition::Property(d) => &d.symbol,
            Definition::Type(td) => td.symbol(),
        }
    }
}

impl TypeDefinition {
    /// The AUID that identifies the type.
    pub fn identification(&self) -> &Auid {
        match self {
            TypeDefinition::Character(d) => &d.identification,
            TypeDefinition::Enumeration(d) => &d.identification,
            TypeDefinition::ExtendibleEnumeration(d) => &d.identification,
            TypeDefinition::FixedArray(d) => &d.identification,
            TypeDefinition::Float(d) => &d.identification,
            TypeDefinition::Indirect(d) => &d.identification,
            TypeDefinition::Integer(d) => &d.identification,
            TypeDefinition::LensSerialFloat(d) => &d.identification,
            TypeDefinition::Opaque(d) => &d.identification,
            TypeDefinition::Record(d) => &d.identification,
            TypeDefinition::Rename(d) => &d.identification,
            TypeDefinition::Set(d) => &d.identification,
            TypeDefinition::Stream(d) => &d.identification,
            TypeDefinition::String(d) => &d.identification,
            TypeDefinition::StrongReference(d) => &d.identification,
            TypeDefinition::VariableArray(d) => &d.identification,
            TypeDefinition::WeakReference(d) => &d.identification,
        }
    }

    /// The symbol of the type.
    pub fn symbol(&self) -> &str {
        match self {
            TypeDefinition::Character(d) => &d.symbol,
            TypeDefinition::Enumeration(d) => &d.symbol,
            TypeDefinition::ExtendibleEnumeration(d) => &d.symbol,
            TypeDefinition::FixedArray(d) => &d.symbol,
            TypeDefinition::Float(d) => &d.symbol,
            TypeDefinition::Indirect(d) => &d.symbol,
            TypeDefinition::Integer(d) => &d.symbol,
            TypeDefinition::LensSerialFloat(d) => &d.symbol,
            TypeDefinition::Opaque(d) => &d.symbol,
            TypeDefinition::Record(d) => &d.symbol,
            TypeDefinition::Rename(d) => &d.symbol,
            TypeDefinition::Set(d) => &d.symbol,
            TypeDefinition::Stream(d) => &d.symbol,
            TypeDefinition::String(d) => &d.symbol,
            TypeDefinition::StrongReference(d) => &d.symbol,
            TypeDefinition::VariableArray(d) => &d.symbol,
            TypeDefinition::WeakReference(d) => &d.symbol,
        }
    }

    /// The namespace URI of the type.
    pub fn namespace(&self) -> &str {
        match self {
            TypeDefinition::Character(d) => &d.namespace,
            TypeDefinition::Enumeration(d) => &d.namespace,
            TypeDefinition::ExtendibleEnumeration(d) => &d.namespace,
            TypeDefinition::FixedArray(d) => &d.namespace,
            TypeDefinition::Float(d) => &d.namespace,
            TypeDefinition::Indirect(d) => &d.namespace,
            TypeDefinition::Integer(d) => &d.namespace,
            TypeDefinition::LensSerialFloat(d) => &d.namespace,
            TypeDefinition::Opaque(d) => &d.namespace,
            TypeDefinition::Record(d) => &d.namespace,
            TypeDefinition::Rename(d) => &d.namespace,
            TypeDefinition::Set(d) => &d.namespace,
            TypeDefinition::Stream(d) => &d.namespace,
            TypeDefinition::String(d) => &d.namespace,
            TypeDefinition::StrongReference(d) => &d.namespace,
            TypeDefinition::VariableArray(d) => &d.namespace,
            TypeDefinition::WeakReference(d) => &d.namespace,
        }
    }
}
