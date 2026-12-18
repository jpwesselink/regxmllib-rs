//! XML Schema generation from RegXML metadictionaries (SMPTE ST 2001-1,
//! clause 9, Rules 4–6), ported from Java regxmllib's `XMLSchemaBuilder`.
//!
//! [`XmlSchemaBuilder::from_dictionary`] makes one XSD per metadictionary,
//! that is per namespace. Definitions of one dictionary may refer to
//! definitions of another, as long as the resolver given to the builder
//! knows them; the XSD then imports that namespace. The XSDs rely on the
//! baseline schema [`BASELINE_SCHEMA`] (`reg.xsd`, Rules 1–2), which
//! includes the metadictionary schema [`METADICT_SCHEMA`], and
//! [`include_schema`] writes the `include.xsd` that imports them all.

use std::collections::HashSet;
use std::io::Write;

use quick_xml::{
    events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event},
    Writer,
};
use smpte_types::{Auid, Ul};

use regxml_dict::{
    definition::{
        CharacterTypeDef, ClassDefinition, EnumerationTypeDef, ExtEnumTypeDef, FixedArrayTypeDef,
        FloatTypeDef, IndirectTypeDef, IntegerTypeDef, LensSerialFloatTypeDef, OpaqueTypeDef,
        PropertyDefinition, RecordTypeDef, RenameTypeDef, SetTypeDef, StreamTypeDef, StringTypeDef,
        StrongReferenceTypeDef, TypeDefinition, VariableArrayTypeDef, WeakReferenceTypeDef,
    },
    Definition, DefinitionResolver, MetaDictionary,
};

use crate::{
    event::{EventCode, EventHandler, EventHandlerDecision, FragmentEvent},
    fragment::REGXML_NS,
    FragmentError,
};

const XSD_NS: &str = "http://www.w3.org/2001/XMLSchema";
const XLINK_NS: &str = "http://www.w3.org/1999/xlink";
/// Where the XLink schema is. ST 2001-1 Rule 2 names a copy at
/// `http://www.loc.gov/standards/mets/xlink.xsd`, which now redirects to
/// https; xmllint does not follow that, and fetches the W3C one.
const XLINK_LOC: &str = "http://www.w3.org/1999/xlink.xsd";

/// The baseline schema (`reg.xsd`): the data types and global attributes
/// of the `reg:` namespace (ST 2001-1 §9.1 Rule 1, §9.2 Rule 2 and the
/// types of §9.6.8 Rule 6.8.1), which every XSD made by
/// [`XmlSchemaBuilder`] refers to, in the baseline namespace this crate
/// writes ([`REGXML_NS`]). Written from the schema fragments of ST 2001-1;
/// a comment at its top lists where it departs from them.
///
/// It includes the metadictionary schema of Annex A, as Rule 1 asks, by
/// the file name [`METADICT_SCHEMA_FILE`]: write [`METADICT_SCHEMA`] next
/// to it.
pub const BASELINE_SCHEMA: &str = include_str!("reg.xsd");

pub use regxml_dict::schema::{METADICT_SCHEMA, METADICT_SCHEMA_FILE};

/// File name of the baseline schema, as Java regxmllib names it.
pub const BASELINE_SCHEMA_FILE: &str = "reg.xsd";

/// File name of the schema that imports all others, as Java regxmllib
/// names it.
pub const INCLUDE_SCHEMA_FILE: &str = "include.xsd";

// ── Well-known definitions (ST 2001-1 rules 5.1, 6.4, 6.8.1) ───────────────

const AUID_AUID: [u8; 16] = ul(0x01, 0x03, 0x01, 0x00);
const UUID_AUID: [u8; 16] = ul(0x01, 0x03, 0x03, 0x00);
const DATE_STRUCT_AUID: [u8; 16] = ul(0x03, 0x01, 0x05, 0x00);
const PACKAGE_ID_AUID: [u8; 16] = ul(0x01, 0x03, 0x02, 0x00);
const RATIONAL_AUID: [u8; 16] = ul(0x03, 0x01, 0x01, 0x00);
const TIME_STRUCT_AUID: [u8; 16] = ul(0x03, 0x01, 0x06, 0x00);
const TIME_STAMP_AUID: [u8; 16] = ul(0x03, 0x01, 0x07, 0x00);
const VERSION_TYPE_AUID: [u8; 16] = ul(0x03, 0x01, 0x03, 0x00);
/// 06.0E.2B.34.01.01.01.02.06.01.01.04.01.01.00.00
const OBJECT_CLASS_AUID: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x01, 0x01, 0x02, 0x06, 0x01, 0x01, 0x04, 0x01, 0x01, 0x00, 0x00,
];
/// 06.0E.2B.34.01.01.01.01.03.01.02.01.02.00.00.00
const BYTE_ORDER_AUID: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x01, 0x01, 0x01, 0x03, 0x01, 0x02, 0x01, 0x02, 0x00, 0x00, 0x00,
];

/// A type UL `06.0E.2B.34.01.04.01.01.{a}.{b}.{c}.{d}.00.00.00.00`.
const fn ul(a: u8, b: u8, c: u8, d: u8) -> [u8; 16] {
    [
        0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, a, b, c, d, 0x00, 0x00, 0x00, 0x00,
    ]
}

/// Whether `id` is the UL `known`, its version byte aside.
fn is(id: &Auid, known: &[u8; 16]) -> bool {
    id.as_ul()
        .is_some_and(|u| u.equals_ignore_version(&Ul::from_bytes(*known)))
}

// ── A small XSD element tree ───────────────────────────────────────────────

/// A node of a generated XSD: an `xs:` element or a comment.
#[derive(Debug, Clone)]
enum Node {
    Elem(XsElem),
    Comment(String),
}

/// An element of the XML Schema namespace (`xs:{name}`).
#[derive(Debug, Clone)]
struct XsElem {
    name: &'static str,
    attrs: Vec<(String, String)>,
    children: Vec<Node>,
}

impl XsElem {
    fn new(name: &'static str) -> Self {
        XsElem {
            name,
            attrs: Vec::new(),
            children: Vec::new(),
        }
    }

    fn attr(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.attrs.push((key.into(), value.into()));
        self
    }

    /// Append `child` and return it, as DOM `appendChild` does.
    fn add(&mut self, child: XsElem) -> &mut XsElem {
        self.children.push(Node::Elem(child));
        match self.children.last_mut() {
            Some(Node::Elem(e)) => e,
            _ => unreachable!(),
        }
    }

    fn comment(&mut self, text: impl Into<String>) {
        self.children.push(Node::Comment(text.into()));
    }

    fn write<W: Write>(&self, w: &mut Writer<W>) -> Result<(), FragmentError> {
        let qname = format!("xs:{}", self.name);
        let mut start = BytesStart::new(qname.as_str());
        for (k, v) in &self.attrs {
            start.push_attribute((k.as_str(), v.as_str()));
        }
        if self.children.is_empty() {
            return w.write_event(Event::Empty(start)).map_err(xe);
        }
        w.write_event(Event::Start(start)).map_err(xe)?;
        for child in &self.children {
            match child {
                Node::Elem(e) => e.write(w)?,
                Node::Comment(c) => write_comment(w, c)?,
            }
        }
        w.write_event(Event::End(BytesEnd::new(qname.as_str())))
            .map_err(xe)
    }
}

fn xe(e: std::io::Error) -> FragmentError {
    FragmentError::Xml(e.to_string())
}

/// A comment, with `--` (not allowed in a comment) broken up.
fn write_comment<W: Write>(w: &mut Writer<W>, text: &str) -> Result<(), FragmentError> {
    let mut text = text.replace("--", "- -");
    if text.ends_with('-') {
        text.push(' ');
    }
    w.write_event(Event::Comment(BytesText::from_escaped(text)))
        .map_err(xe)
}

// ── Schema document ─────────────────────────────────────────────────────────

/// One generated XSD, as Java's `fromDictionary` returns a DOM document:
/// comments may be added before the root, then it is written out.
#[derive(Debug, Clone)]
pub struct SchemaDocument {
    prologue: Vec<String>,
    target_namespace: String,
    schema: XsElem,
}

impl SchemaDocument {
    /// Add a comment before the root element.
    pub fn add_comment(&mut self, text: impl Into<String>) {
        self.prologue.push(text.into());
    }

    /// The target namespace of the schema.
    pub fn target_namespace(&self) -> &str {
        &self.target_namespace
    }

    /// Write the schema as an XML document.
    pub fn write(&self, writer: impl Write) -> Result<(), FragmentError> {
        let mut w = Writer::new_with_indent(writer, b' ', 2);
        w.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))
            .map_err(xe)?;
        for c in &self.prologue {
            write_comment(&mut w, c)?;
        }
        self.schema.write(&mut w)?;
        w.into_inner().write_all(b"\n").map_err(xe)
    }

    /// The schema as a string.
    pub fn to_xml_string(&self) -> Result<String, FragmentError> {
        let mut buf = Vec::new();
        self.write(&mut buf)?;
        String::from_utf8(buf).map_err(|e| FragmentError::Xml(e.to_string()))
    }
}

/// The file name Java regxmllib gives the XSD of the dictionary with
/// scheme URI `uri`: its authority and path, every character other than
/// an ASCII letter or digit replaced by `-`, then `.xsd`.
pub fn schema_file_name(uri: &str) -> String {
    let rest = match uri.split_once("://") {
        Some((_, rest)) => rest,
        // No authority (e.g. a URN): the scheme-specific part.
        None => uri.split_once(':').map_or(uri, |(_, r)| r),
    };
    // Authority and path, without query or fragment.
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let name: String = rest
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    format!("{name}.xsd")
}

/// The `include.xsd` schema: no target namespace, an import of the
/// baseline schema, then of each `(namespace, schema file)`, as Java
/// regxmllib's `GenerateDictionaryXMLSchema` writes it.
pub fn include_schema<'a>(
    schemas: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Result<String, FragmentError> {
    let mut schema = XsElem::new("schema").attr("xmlns:xs", XSD_NS);
    schema.add(
        XsElem::new("import")
            .attr("namespace", REGXML_NS)
            .attr("schemaLocation", BASELINE_SCHEMA_FILE),
    );
    for (ns, file) in schemas {
        schema.add(
            XsElem::new("import")
                .attr("namespace", ns)
                .attr("schemaLocation", file),
        );
    }
    let doc = SchemaDocument {
        prologue: Vec::new(),
        target_namespace: String::new(),
        schema,
    };
    doc.to_xml_string()
}

// ── Namespace prefixes ──────────────────────────────────────────────────────

/// Prefixes `r0`, `r1`, … for the namespaces a schema refers to, in the
/// order of first use (Java's NamespacePrefixMapper).
#[derive(Default)]
struct Prefixes(Vec<String>);

impl Prefixes {
    fn prefix_of(&mut self, uri: &str) -> String {
        let i = match self.0.iter().position(|u| u == uri) {
            Some(i) => i,
            None => {
                self.0.push(uri.to_owned());
                self.0.len() - 1
            }
        };
        format!("r{i}")
    }
}

// ── XmlSchemaBuilder ────────────────────────────────────────────────────────

/// Generates XML Schemas from RegXML metadictionaries according to the
/// model mapping rules of SMPTE ST 2001-1 (Rules 4–6). The schemas
/// validate RegXML fragments such as [`crate::FragmentBuilder`] writes.
pub struct XmlSchemaBuilder<'dict, R: DefinitionResolver> {
    resolver: &'dict R,
    handler: Option<Box<dyn EventHandler>>,
    prefixes: Prefixes,
}

impl<'dict, R: DefinitionResolver> XmlSchemaBuilder<'dict, R> {
    /// A builder for any metadictionary `resolver` covers (typically a
    /// [`regxml_dict::MetaDictionaryCollection`]).
    pub fn new(resolver: &'dict R) -> Self {
        XmlSchemaBuilder {
            resolver,
            handler: None,
            prefixes: Prefixes::default(),
        }
    }

    /// Receive the events of the generation. Without a handler, events are
    /// dropped and generation goes on; a handler that returns
    /// [`EventHandlerDecision::Abort`] stops it with an error.
    pub fn with_event_handler(mut self, h: Box<dyn EventHandler>) -> Self {
        self.handler = Some(h);
        self
    }

    /// Generate the XSD of `dict`, whose target namespace is the
    /// dictionary's scheme URI. A definition may refer to definitions of
    /// another dictionary, if the resolver given at creation knows them.
    ///
    /// Definitions are taken in order of symbol (then identification), so
    /// that the output does not depend on hash order.
    pub fn from_dictionary(
        &mut self,
        dict: &MetaDictionary,
    ) -> Result<SchemaDocument, FragmentError> {
        self.prefixes = Prefixes::default();
        let target = dict.scheme_uri.as_str();

        let mut schema = XsElem::new("schema")
            .attr("xmlns:xs", XSD_NS)
            .attr("targetNamespace", target)
            .attr("xmlns:reg", REGXML_NS)
            .attr("xmlns:xlink", XLINK_NS)
            .attr("elementFormDefault", "qualified")
            .attr("attributeFormDefault", "unqualified");
        schema.add(
            XsElem::new("import")
                .attr("namespace", XLINK_NS)
                .attr("schemaLocation", XLINK_LOC),
        );
        schema.add(XsElem::new("import").attr("namespace", REGXML_NS));

        let mut defs: Vec<&Definition> = dict.all_definitions().collect();
        defs.sort_by_cached_key(|d| (d.symbol().to_owned(), d.identification().to_string()));

        for def in defs {
            match def {
                Definition::Class(c) => self.apply_rule4(&mut schema, c)?,
                Definition::Property(p) => self.apply_rule5(&mut schema, p)?,
                Definition::Type(t) => self.apply_rule6(&mut schema, t)?,
            }
        }

        // Declare the prefixes used and import their namespaces, the
        // target namespace aside.
        let mut imports = Vec::new();
        for (i, uri) in self.prefixes.0.iter().enumerate() {
            schema.attrs.push((format!("xmlns:r{i}"), uri.clone()));
            if uri != target {
                imports.push(Node::Elem(XsElem::new("import").attr("namespace", uri)));
            }
        }
        schema.children.splice(0..0, imports);

        Ok(SchemaDocument {
            prologue: Vec::new(),
            target_namespace: target.to_owned(),
            schema,
        })
    }

    fn qname(&mut self, ns: &str, name: &str) -> String {
        format!("{}:{name}", self.prefixes.prefix_of(ns))
    }

    /// Report an event; an error if the handler asks to stop.
    fn handle_event(
        &mut self,
        code: EventCode,
        reason: &str,
        at: &str,
    ) -> Result<(), FragmentError> {
        let ev = FragmentEvent {
            code,
            severity: code.severity(),
            reason: reason.to_owned(),
            location: at.to_owned(),
        };
        if let Some(h) = self.handler.as_mut() {
            if h.handle(&ev) == EventHandlerDecision::Abort {
                return Err(FragmentError::Fatal(format!("{reason} at {at}")));
            }
        }
        Ok(())
    }

    /// An UNKNOWN_TYPE event, kept as a comment in `parent`.
    fn unknown_type(
        &mut self,
        parent: &mut XsElem,
        reason: String,
        at: String,
    ) -> Result<(), FragmentError> {
        self.handle_event(EventCode::UnknownType, &reason, &at)?;
        parent.comment(reason);
        Ok(())
    }

    // ── Rule 4: class definitions ─────────────────────────────────────────

    fn apply_rule4(
        &mut self,
        root: &mut XsElem,
        def: &ClassDefinition,
    ) -> Result<(), FragmentError> {
        let mut element = XsElem::new("element").attr("name", &def.symbol);
        if !def.is_concrete {
            element = element.attr("abstract", "true");
        }
        let mut complex_type = XsElem::new("complexType");
        let mut all = XsElem::new("all");

        // Whether the class has a unique identifier property, and whether
        // one such property is required.
        let mut uid: Option<bool> = None;
        // A property is declared once, also when it is an alias of the
        // class and of an ancestor (a particle may not repeat in xs:all).
        let mut seen: HashSet<Auid> = HashSet::new();
        let mut visited: HashSet<Auid> = HashSet::new();
        let mut cdef = Some(def);

        while let Some(c) = cdef {
            if !visited.insert(c.identification) {
                break;
            }
            for id in self.resolver.get_members_of(c) {
                let Some(Definition::Property(p)) = self.resolver.get_definition(&id) else {
                    self.unknown_type(
                        &mut all,
                        format!("Cannot resolve property {id}"),
                        format!("Class {}", c.identification),
                    )?;
                    continue;
                };
                if !seen.insert(p.identification) {
                    continue;
                }
                let mut e = XsElem::new("element").attr("ref", self.qname(&p.namespace, &p.symbol));
                if p.is_optional || is(&p.identification, &OBJECT_CLASS_AUID) {
                    e = e.attr("minOccurs", "0");
                }
                // reg:uid is declared for a class with a property that is
                // a unique identifier; it holds the value of that property.
                if p.is_unique_identifier {
                    uid = Some(uid.unwrap_or(false) || !p.is_optional);
                }
                all.add(e);
            }
            cdef = match c.parent_class {
                Some(parent) => match self.resolver.get_definition(&parent) {
                    Some(Definition::Class(pc)) => Some(pc),
                    _ => None,
                },
                None => None,
            };
        }

        complex_type.add(all);
        // Required, as ST 2001-1 Rule 4 and Java regxmllib give it, unless
        // the unique identifier property is optional: an object without
        // that property has no value for reg:uid.
        if let Some(required) = uid {
            complex_type.add(
                XsElem::new("attribute")
                    .attr("ref", "reg:uid")
                    .attr("use", if required { "required" } else { "optional" }),
            );
        }
        complex_type.add(
            XsElem::new("attribute")
                .attr("ref", "reg:path")
                .attr("use", "optional"),
        );
        element.add(complex_type);
        root.add(element);
        Ok(())
    }

    // ── Rule 5: property definitions ──────────────────────────────────────

    fn apply_rule5(
        &mut self,
        root: &mut XsElem,
        def: &PropertyDefinition,
    ) -> Result<(), FragmentError> {
        let mut elem = XsElem::new("element").attr("name", &def.symbol);
        if is(&def.identification, &BYTE_ORDER_AUID) {
            // Rule 5.1
            elem = elem.attr("type", "reg:ByteOrderType");
        } else {
            let Some(Definition::Type(t)) = self.resolver.get_definition(&def.property_type) else {
                return Err(FragmentError::Fatal(format!(
                    "Type UL does not resolve at Element {}",
                    def.identification
                )));
            };
            elem = elem.attr("type", self.qname(t.namespace(), t.symbol()));
        }
        root.add(elem);
        Ok(())
    }

    // ── Rule 6: type definitions ──────────────────────────────────────────

    fn apply_rule6(
        &mut self,
        root: &mut XsElem,
        def: &TypeDefinition,
    ) -> Result<(), FragmentError> {
        match def {
            TypeDefinition::Character(d) => self.apply_rule6_1(root, d),
            TypeDefinition::Enumeration(d) => self.apply_rule6_2(root, d),
            TypeDefinition::ExtendibleEnumeration(d) => self.apply_rule6_3(root, d),
            TypeDefinition::FixedArray(d) => self.apply_rule6_4(root, d)?,
            TypeDefinition::Indirect(d) => {
                // No element of its own (as Java regxmllib).
                self.apply_rule6_5(root, d);
                return Ok(());
            }
            TypeDefinition::Integer(d) => self.apply_rule6_6(root, d),
            TypeDefinition::Opaque(d) => {
                // No element of its own (as Java regxmllib).
                self.apply_rule6_7(root, d);
                return Ok(());
            }
            TypeDefinition::Record(d) => self.apply_rule6_8(root, d)?,
            TypeDefinition::Rename(d) => self.apply_rule6_9(root, d)?,
            TypeDefinition::Set(d) => self.apply_rule6_10(root, d)?,
            TypeDefinition::Stream(d) => self.apply_rule6_11(root, d),
            TypeDefinition::String(d) => self.apply_rule6_12(root, d),
            TypeDefinition::StrongReference(d) => self.apply_rule6_13(root, d)?,
            TypeDefinition::VariableArray(d) => self.apply_rule6_14(root, d)?,
            TypeDefinition::WeakReference(d) => self.apply_rule6_15(root, d),
            TypeDefinition::Float(d) => self.apply_rule6_alpha(root, d),
            TypeDefinition::LensSerialFloat(d) => self.apply_rule6_beta(root, d),
        }
        self.apply_rule6_sub2(root, def);
        Ok(())
    }

    /// The element of a type: `<element name="{name}" type="{name}"/>`.
    fn apply_rule6_sub2(&mut self, root: &mut XsElem, def: &TypeDefinition) {
        let t = self.qname(def.namespace(), def.symbol());
        root.add(
            XsElem::new("element")
                .attr("name", def.symbol())
                .attr("type", t),
        );
    }

    /// Rule 6.1, Character.
    fn apply_rule6_1(&mut self, root: &mut XsElem, def: &CharacterTypeDef) {
        root.add(XsElem::new("complexType").attr("name", &def.symbol))
            .add(XsElem::new("simpleContent"))
            .add(XsElem::new("extension").attr("base", "xs:string"))
            .add(
                XsElem::new("attribute")
                    .attr("ref", "reg:escaped")
                    .attr("use", "optional"),
            );
    }

    /// Rule 6.2, Enumeration.
    fn apply_rule6_2(&mut self, root: &mut XsElem, def: &EnumerationTypeDef) {
        let restriction = root
            .add(XsElem::new("simpleType").attr("name", &def.symbol))
            .add(XsElem::new("restriction").attr("base", "xs:token"));
        for e in &def.elements {
            restriction.add(XsElem::new("enumeration").attr("value", &e.name));
        }
    }

    /// Rule 6.3, Extendible Enumeration: any AUID (ST 2001-1 does not
    /// allow arbitrary AUIDs; Java regxmllib notes this should be
    /// corrected).
    fn apply_rule6_3(&mut self, root: &mut XsElem, def: &ExtEnumTypeDef) {
        root.add(XsElem::new("simpleType").attr("name", &def.symbol))
            .add(XsElem::new("restriction").attr("base", "reg:AUID"));
    }

    /// Rule 6.4, Fixed Array.
    fn apply_rule6_4(
        &mut self,
        root: &mut XsElem,
        def: &FixedArrayTypeDef,
    ) -> Result<(), FragmentError> {
        let elemdef = self.resolver.get_definition(&def.element_type);
        let count = def.element_count.to_string();

        if is(&def.identification, &UUID_AUID) {
            root.add(XsElem::new("simpleType").attr("name", "UUID"))
                .add(XsElem::new("restriction").attr("base", "xs:anyURI"))
                .add(XsElem::new("pattern").attr(
                    "value",
                    "urn:uuid:[0-9a-fA-F]{8}-([0-9a-fA-F]{4}-){3}[0-9a-fA-F]{12}",
                ));
        } else if let Some(Definition::Type(TypeDefinition::StrongReference(sr))) = elemdef {
            // Rule 6.4.1
            let mut choice = XsElem::new("choice")
                .attr("minOccurs", &count)
                .attr("maxOccurs", &count);
            self.referenced_classes(&mut choice, sr, &def.symbol)?;
            root.add(XsElem::new("complexType").attr("name", &def.symbol))
                .children
                .push(Node::Elem(choice));
        } else if let Some(r) = self.element_ref(root, elemdef, &def.element_type, &def.symbol)? {
            // Rule 6.4.2
            root.add(XsElem::new("complexType").attr("name", &def.symbol))
                .add(XsElem::new("sequence"))
                .add(
                    XsElem::new("element")
                        .attr("minOccurs", &count)
                        .attr("maxOccurs", &count)
                        .attr("ref", r),
                );
        }
        Ok(())
    }

    /// The QName of the element of the element type `elemdef` of type
    /// `symbol`, or an UNKNOWN_TYPE event (Java fails on a null there).
    fn element_ref(
        &mut self,
        root: &mut XsElem,
        elemdef: Option<&Definition>,
        id: &Auid,
        symbol: &str,
    ) -> Result<Option<String>, FragmentError> {
        match elemdef {
            Some(Definition::Type(t)) => Ok(Some(self.qname(t.namespace(), t.symbol()))),
            _ => {
                self.unknown_type(
                    root,
                    format!("Cannot resolve element type {id}"),
                    format!("Definition {symbol}"),
                )?;
                Ok(None)
            }
        }
    }

    /// The classes a strong reference may point to (rule 6.4.1a): the
    /// referenced class, if concrete, and its concrete subclasses.
    fn referenced_classes(
        &mut self,
        choice: &mut XsElem,
        sr: &StrongReferenceTypeDef,
        complex_type: &str,
    ) -> Result<(), FragmentError> {
        match self.resolver.get_definition(&sr.referenced_type) {
            Some(Definition::Class(parent)) => {
                let mut visited = HashSet::new();
                self.apply_rule6_4_1a(choice, parent, &mut visited)
            }
            _ => self.unknown_type(
                choice,
                format!("Cannot resolve referenced type {}", sr.referenced_type),
                format!("Definition {} at ComplexType {complex_type}", sr.symbol),
            ),
        }
    }

    fn apply_rule6_4_1a(
        &mut self,
        root: &mut XsElem,
        cdef: &ClassDefinition,
        visited: &mut HashSet<Auid>,
    ) -> Result<(), FragmentError> {
        if !visited.insert(cdef.identification) {
            return Ok(());
        }
        if cdef.is_concrete {
            let r = self.qname(&cdef.namespace, &cdef.symbol);
            root.add(XsElem::new("element").attr("ref", r));
        }
        for id in self.resolver.get_subclasses_of(cdef) {
            match self.resolver.get_definition(&id) {
                Some(Definition::Class(child)) => self.apply_rule6_4_1a(root, child, visited)?,
                _ => self.unknown_type(
                    root,
                    format!("Cannot resolve subclass {id}"),
                    format!("Class {}", cdef.identification),
                )?,
            }
        }
        Ok(())
    }

    /// Rule 6.5, Indirect: any content, not validated. Mixed content and
    /// `processContents="skip"` as ST 2001-1 gives them (Java regxmllib
    /// leaves both out, so that it rejects an Indirect value of text).
    fn apply_rule6_5(&mut self, root: &mut XsElem, def: &IndirectTypeDef) {
        let restriction = root
            .add(XsElem::new("complexType").attr("name", &def.symbol))
            .add(XsElem::new("complexContent").attr("mixed", "true"))
            .add(XsElem::new("restriction").attr("base", "xs:anyType"));
        restriction.add(XsElem::new("sequence")).add(
            XsElem::new("any")
                .attr("minOccurs", "0")
                .attr("maxOccurs", "unbounded")
                .attr("processContents", "skip"),
        );
        restriction.add(
            XsElem::new("attribute")
                .attr("ref", "reg:actualType")
                .attr("use", "required"),
        );
        restriction.add(
            XsElem::new("attribute")
                .attr("ref", "reg:escaped")
                .attr("use", "optional"),
        );
    }

    /// Rule 6.6, Integer: the XSD integer type of the size, or hex.
    fn apply_rule6_6(&mut self, root: &mut XsElem, def: &IntegerTypeDef) {
        let typename = match (def.size, def.is_signed) {
            (1, true) => Some("xs:byte"),
            (1, false) => Some("xs:unsignedByte"),
            (2, true) => Some("xs:short"),
            (2, false) => Some("xs:unsignedShort"),
            (4, true) => Some("xs:int"),
            (4, false) => Some("xs:unsignedInt"),
            (8, true) => Some("xs:long"),
            (8, false) => Some("xs:unsignedLong"),
            _ => None,
        };
        let pattern = format!("0x[0-9a-fA-F]{{1,{}}}", 2 * u32::from(def.size));
        let union = root
            .add(XsElem::new("simpleType").attr("name", &def.symbol))
            .add(XsElem::new("union"));
        let decimal = union.add(XsElem::new("simpleType"));
        match typename {
            Some(t) => {
                decimal.add(XsElem::new("restriction").attr("base", t));
            }
            None => {
                // Another size (UInt48 of the SMPTE registers, which
                // Java regxmllib does not know): an integer in its range.
                let (min, max) = integer_range(def.size, def.is_signed);
                let r = decimal.add(XsElem::new("restriction").attr("base", "xs:integer"));
                r.add(XsElem::new("minInclusive").attr("value", min));
                r.add(XsElem::new("maxInclusive").attr("value", max));
            }
        }
        union
            .add(XsElem::new("simpleType"))
            .add(XsElem::new("restriction").attr("base", "xs:string"))
            .add(XsElem::new("pattern").attr("value", pattern));
    }

    /// Rule 6.7, Opaque.
    fn apply_rule6_7(&mut self, root: &mut XsElem, def: &OpaqueTypeDef) {
        let extension = root
            .add(XsElem::new("complexType").attr("name", &def.symbol))
            .add(XsElem::new("simpleContent"))
            .add(XsElem::new("extension").attr("base", "reg:HexByteArrayType"));
        extension.add(
            XsElem::new("attribute")
                .attr("ref", "reg:actualType")
                .attr("use", "required"),
        );
        extension.add(
            XsElem::new("attribute")
                .attr("ref", "reg:byteOrder")
                .attr("use", "required"),
        );
    }

    /// Rule 6.8, Record; rule 6.8.1 for the records with a well-known
    /// string form (AUID, DateStruct, PackageID, Rational, TimeStruct,
    /// TimeStamp, VersionType).
    fn apply_rule6_8(
        &mut self,
        root: &mut XsElem,
        def: &RecordTypeDef,
    ) -> Result<(), FragmentError> {
        let id = &def.identification;
        if is(id, &AUID_AUID) {
            let r = root
                .add(XsElem::new("simpleType").attr("name", "AUID"))
                .add(XsElem::new("restriction").attr("base", "xs:anyURI"));
            r.add(
                XsElem::new("pattern")
                    .attr("value", r"urn:smpte:ul:([0-9a-fA-F]{8}\.){3}[0-9a-fA-F]{8}"),
            );
            r.add(XsElem::new("pattern").attr(
                "value",
                "urn:uuid:[0-9a-fA-F]{8}-([0-9a-fA-F]{4}-){3}[0-9a-fA-F]{12}",
            ));
        } else if is(id, &DATE_STRUCT_AUID) {
            date_time_union(root, "DateStruct", "xs:date", "0000-00-00Z");
        } else if is(id, &PACKAGE_ID_AUID) {
            root.add(XsElem::new("simpleType").attr("name", "PackageIDType"))
                .add(XsElem::new("restriction").attr("base", "xs:string"))
                .add(XsElem::new("pattern").attr(
                    "value",
                    r"urn:smpte:umid:([0-9a-fA-F]{8}\.){7}[0-9a-fA-F]{8}",
                ));
        } else if is(id, &RATIONAL_AUID) {
            root.add(XsElem::new("simpleType").attr("name", "Rational"))
                .add(XsElem::new("restriction").attr("base", "xs:string"))
                .add(XsElem::new("pattern").attr("value", r"\-?\d{1,10}(/\-?\d{1,10})?"));
        } else if is(id, &TIME_STRUCT_AUID) {
            date_time_union(root, "TimeStruct", "xs:time", "00:00:00Z");
        } else if is(id, &TIME_STAMP_AUID) {
            date_time_union(root, "TimeStamp", "xs:dateTime", "0000-00-00T00:00:00Z");
        } else if is(id, &VERSION_TYPE_AUID) {
            root.add(XsElem::new("simpleType").attr("name", "VersionType"))
                .add(XsElem::new("restriction").attr("base", "xs:string"))
                .add(XsElem::new("pattern").attr("value", r"\-?\d{1,3}\.\-?\d{1,3}"));
        } else {
            let mut sequence = XsElem::new("sequence");
            for member in &def.members {
                let Some(Definition::Type(t)) = self.resolver.get_definition(&member.field_type)
                else {
                    return Err(FragmentError::Fatal(format!(
                        "Bad type {} at member {}.",
                        member.field_type, member.name
                    )));
                };
                let t = self.qname(t.namespace(), t.symbol());
                sequence.add(
                    XsElem::new("element")
                        .attr("name", &member.name)
                        .attr("type", t),
                );
            }
            root.add(XsElem::new("complexType").attr("name", &def.symbol))
                .children
                .push(Node::Elem(sequence));
        }
        Ok(())
    }

    /// Rule 6.9, Rename: a restriction of the renamed type if that is a
    /// simple type, else an extension of it.
    fn apply_rule6_9(
        &mut self,
        root: &mut XsElem,
        def: &RenameTypeDef,
    ) -> Result<(), FragmentError> {
        let Some(Definition::Type(orig)) = self.resolver.get_definition(&def.renamed_type) else {
            return self.unknown_type(
                root,
                format!("Cannot resolve renamed type {}", def.renamed_type),
                format!("Definition {}", def.symbol),
            );
        };
        // Generate the renamed type aside to see what kind it is.
        let mut dummy = XsElem::new("dummy");
        self.apply_rule6(&mut dummy, orig)?;
        let first = dummy.children.iter().find_map(|n| match n {
            Node::Elem(e) => Some(e),
            Node::Comment(_) => None,
        });
        let base = self.qname(orig.namespace(), orig.symbol());
        match first {
            Some(e) if e.name == "simpleType" => {
                root.add(XsElem::new("simpleType").attr("name", &def.symbol))
                    .add(XsElem::new("restriction").attr("base", base));
            }
            _ => {
                root.add(XsElem::new("complexType").attr("name", &def.symbol))
                    .add(XsElem::new("complexContent"))
                    .add(XsElem::new("extension").attr("base", base));
            }
        }
        Ok(())
    }

    /// Rule 6.10, Set.
    fn apply_rule6_10(&mut self, root: &mut XsElem, def: &SetTypeDef) -> Result<(), FragmentError> {
        let elemdef = self.resolver.get_definition(&def.element_type);
        if let Some(Definition::Type(TypeDefinition::StrongReference(sr))) = elemdef {
            let mut choice = XsElem::new("choice")
                .attr("minOccurs", "0")
                .attr("maxOccurs", "unbounded");
            self.referenced_classes(&mut choice, sr, &def.symbol)?;
            root.add(XsElem::new("complexType").attr("name", &def.symbol))
                .children
                .push(Node::Elem(choice));
        } else if let Some(r) = self.element_ref(root, elemdef, &def.element_type, &def.symbol)? {
            unbounded_sequence(root, &def.symbol, r);
        }
        Ok(())
    }

    /// Rule 6.11, Stream.
    fn apply_rule6_11(&mut self, root: &mut XsElem, def: &StreamTypeDef) {
        let ct = root.add(XsElem::new("complexType").attr("name", &def.symbol));
        for r in ["reg:stream", "xlink:href", "reg:byteOrder"] {
            ct.add(
                XsElem::new("attribute")
                    .attr("ref", r)
                    .attr("use", "optional"),
            );
        }
    }

    /// Rule 6.12, String.
    fn apply_rule6_12(&mut self, root: &mut XsElem, def: &StringTypeDef) {
        root.add(XsElem::new("complexType").attr("name", &def.symbol))
            .add(XsElem::new("simpleContent"))
            .add(XsElem::new("extension").attr("base", "xs:string"))
            .add(
                XsElem::new("attribute")
                    .attr("ref", "reg:escaped")
                    .attr("use", "optional"),
            );
    }

    /// Rule 6.13, Strong Object Reference.
    fn apply_rule6_13(
        &mut self,
        root: &mut XsElem,
        def: &StrongReferenceTypeDef,
    ) -> Result<(), FragmentError> {
        let mut choice = XsElem::new("choice");
        self.referenced_classes(&mut choice, def, &def.symbol)?;
        root.add(XsElem::new("complexType").attr("name", &def.symbol))
            .children
            .push(Node::Elem(choice));
        Ok(())
    }

    /// Rule 6.14, Variable Array.
    fn apply_rule6_14(
        &mut self,
        root: &mut XsElem,
        def: &VariableArrayTypeDef,
    ) -> Result<(), FragmentError> {
        let elemdef = self.resolver.get_definition(&def.element_type);
        let elem_type = match elemdef {
            Some(Definition::Type(t)) => Some(t),
            _ => None,
        };
        if let Some(TypeDefinition::StrongReference(sr)) = elem_type {
            // Rule 6.14.1
            let mut choice = XsElem::new("choice")
                .attr("minOccurs", "0")
                .attr("maxOccurs", "unbounded");
            self.referenced_classes(&mut choice, sr, &def.symbol)?;
            root.add(XsElem::new("complexType").attr("name", &def.symbol))
                .children
                .push(Node::Elem(choice));
        } else if def.symbol == "DataValue"
            && !elem_type.is_some_and(|t| {
                matches!(t, TypeDefinition::Character(_)) || t.symbol().contains("StringArray")
            })
        {
            // Rule 6.14.3
            root.add(XsElem::new("simpleType").attr("name", "DataValue"))
                .add(XsElem::new("restriction").attr("base", "reg:HexByteArrayType"));
        } else if let Some(r) = self.element_ref(root, elemdef, &def.element_type, &def.symbol)? {
            // Rule 6.14.2 (Character elements, or a StringArray type) and
            // rule 6.14.4 (any other) give the same XSD.
            unbounded_sequence(root, &def.symbol, r);
        }
        Ok(())
    }

    /// Rule 6.15, Weak Object Reference.
    fn apply_rule6_15(&mut self, root: &mut XsElem, def: &WeakReferenceTypeDef) {
        root.add(XsElem::new("simpleType").attr("name", &def.symbol))
            .add(XsElem::new("restriction").attr("base", "reg:TargetType"));
    }

    /// Float (rule 6.α of Java regxmllib; not in ST 2001-1).
    fn apply_rule6_alpha(&mut self, root: &mut XsElem, def: &FloatTypeDef) {
        let typename = match def.size {
            2 | 4 => "xs:float",
            8 => "xs:double",
            _ => "ERROR",
        };
        root.add(XsElem::new("simpleType").attr("name", &def.symbol))
            .add(XsElem::new("restriction").attr("base", typename));
    }

    /// Lens serial float (rule 6.β of Java regxmllib; not in ST 2001-1).
    fn apply_rule6_beta(&mut self, root: &mut XsElem, def: &LensSerialFloatTypeDef) {
        root.add(XsElem::new("simpleType").attr("name", &def.symbol))
            .add(XsElem::new("restriction").attr("base", "xs:decimal"));
    }
}

/// `<complexType name="{name}"><sequence><element ref="{r}" minOccurs="0"
/// maxOccurs="unbounded"/></sequence></complexType>`
fn unbounded_sequence(root: &mut XsElem, name: &str, r: String) {
    root.add(XsElem::new("complexType").attr("name", name))
        .add(XsElem::new("sequence"))
        .add(
            XsElem::new("element")
                .attr("minOccurs", "0")
                .attr("maxOccurs", "unbounded")
                .attr("ref", r),
        );
}

/// The smallest and largest value of an integer of `size` bytes (at most
/// 16), as decimal strings.
fn integer_range(size: u8, signed: bool) -> (String, String) {
    let bits = 8 * u32::from(size.clamp(1, 16));
    match (signed, bits) {
        (true, 128) => (i128::MIN.to_string(), i128::MAX.to_string()),
        (true, _) => {
            let half = 1i128 << (bits - 1);
            ((-half).to_string(), (half - 1).to_string())
        }
        (false, 128) => ("0".to_owned(), u128::MAX.to_string()),
        (false, _) => ("0".to_owned(), ((1u128 << bits) - 1).to_string()),
    }
}

/// Rule 6.8.1 for DateStruct, TimeStruct and TimeStamp: the XSD type with
/// a time zone, or the all-zero value.
fn date_time_union(root: &mut XsElem, name: &str, base: &str, zero: &str) {
    let union = root
        .add(XsElem::new("simpleType").attr("name", name))
        .add(XsElem::new("union"));
    union
        .add(XsElem::new("simpleType"))
        .add(XsElem::new("restriction").attr("base", base))
        .add(XsElem::new("pattern").attr("value", r".+(((\+|\-)\d\d:\d\d)|Z)"));
    union
        .add(XsElem::new("simpleType"))
        .add(XsElem::new("restriction").attr("base", "xs:string"))
        .add(XsElem::new("enumeration").attr("value", zero));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_follow_java() {
        assert_eq!(
            schema_file_name("http://www.smpte-ra.org/reg/335/2012"),
            "www-smpte-ra-org-reg-335-2012.xsd"
        );
        assert_eq!(
            schema_file_name("http://www.smpte-ra.org/reg/395/2014/13/1/aaf"),
            "www-smpte-ra-org-reg-395-2014-13-1-aaf.xsd"
        );
    }

    #[test]
    fn baseline_is_in_the_crate_namespace() {
        assert!(BASELINE_SCHEMA.contains(&format!("targetNamespace=\"{REGXML_NS}\"")));
    }

    #[test]
    fn baseline_includes_the_metadictionary_schema() {
        assert!(BASELINE_SCHEMA.contains(&format!(
            "<xs:include schemaLocation=\"{METADICT_SCHEMA_FILE}\"/>"
        )));
        assert!(BASELINE_SCHEMA.contains(&format!("schemaLocation=\"{XLINK_LOC}\"")));
    }
}
