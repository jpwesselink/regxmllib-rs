use std::collections::{HashMap, HashSet};
use std::io::Write;

use quick_xml::{
    events::{BytesEnd, BytesStart, BytesText, Event},
    Writer,
};
use regxml_dict::{
    definition::{ClassDefinition, Definition, PropertyDefinition, TypeDefinition},
    DefinitionResolver,
};
use smpte_klv::LocalSet;
use smpte_types::{Auid, Ul};

use crate::{
    event::{EventCode, EventHandlerDecision, FragmentEvent},
    EventHandler, FragmentError,
};

// ── Namespace constants ───────────────────────────────────────────────────────

/// RegXML baseline namespace (SMPTE ST 2001-1).
pub const REGXML_NS: &str = "http://www.smpte-ra.org/schemas/2001-1b/2013/baseline";
/// The prefix used for [`REGXML_NS`].
pub const REG_PREFIX: &str = "reg";

// ── Special UL constants (byte arrays for compile-time use) ──────────────────
// Bit ordering for equals_with_mask: bit k ↔ byte (15-k), MSB-first.

// InstanceID property (SMPTE ST 335 §8.1): 060e2b34.01010101.01011502.00000000
const INSTANCE_UID_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x15, 0x02, 0x00, 0x00, 0x00, 0x00,
];

// ByteOrder property: 060e2b34.01010101.03010201.02000000
const BYTE_ORDER_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x01, 0x01, 0x01, 0x03, 0x01, 0x02, 0x01, 0x02, 0x00, 0x00, 0x00,
];

// PrimaryPackage property: 060e2b34.01010104.06010104.01080000
const PRIMARY_PACKAGE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x01, 0x01, 0x04, 0x06, 0x01, 0x01, 0x04, 0x01, 0x08, 0x00, 0x00,
];

// LinkedGenerationID property: 060e2b34.01010102.05200701.08000000
const LINKED_GENERATION_ID_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x01, 0x01, 0x02, 0x05, 0x20, 0x07, 0x01, 0x08, 0x00, 0x00, 0x00,
];

// GenerationID property: 060e2b34.01010102.05200701.01000000
const GENERATION_ID_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x01, 0x01, 0x02, 0x05, 0x20, 0x07, 0x01, 0x01, 0x00, 0x00, 0x00,
];

// ApplicationProductID property: 060e2b34.01010102.05200701.07000000
const APPLICATION_PRODUCT_ID_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x01, 0x01, 0x02, 0x05, 0x20, 0x07, 0x01, 0x07, 0x00, 0x00, 0x00,
];

// Type ULs used in Record special-casing (applyRule5_8):
// AUID type: 060e2b34.01040101.01030100.00000000
const AUID_TYPE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x01, 0x03, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
];

// UUID type: 060e2b34.01040101.01030300.00000000
const UUID_TYPE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x01, 0x03, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00,
];

// PackageIDType: 060e2b34.01040101.01030200.00000000
const PACKAGE_ID_TYPE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x01, 0x03, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00,
];

// Rational: 060e2b34.01040101.03010100.00000000
const RATIONAL_TYPE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x03, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
];

// DateStruct: 060e2b34.01040101.03010500.00000000
const DATE_STRUCT_TYPE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x03, 0x01, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
];

// TimeStruct: 060e2b34.01040101.03010600.00000000
/// Boolean (urn:smpte:ul:060e2b34.01040101.01040100.00000000).
const BOOLEAN_TYPE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x01, 0x04, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
];
/// ProductReleaseType (urn:smpte:ul:060e2b34.01040101.02010101.00000000).
const PRODUCT_RELEASE_TYPE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x02, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00,
];
const TIME_STRUCT_TYPE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x03, 0x01, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00,
];

// TimeStamp: 060e2b34.01040101.03010700.00000000
const TIME_STAMP_TYPE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x03, 0x01, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00,
];

// VersionType: 060e2b34.01040101.03010300.00000000
const VERSION_TYPE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x03, 0x01, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00,
];

// Character (UTF-16BE): 060e2b34.01040101.01100100.00000000
const CHARACTER_TYPE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x01, 0x10, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
];

// Char (US-ASCII): 060e2b34.01040101.01100300.00000000
const CHAR_TYPE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x01, 0x10, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00,
];

// UTF8Character: 060e2b34.01040101.01100500.00000000
#[allow(dead_code)]
const UTF8_CHARACTER_TYPE_UL: [u8; 16] = [
    0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x01, 0x10, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
];

// ── Optional callback for resolving an Auid to a human-readable symbol ────────

/// Optional callback for resolving an [`Auid`] to a human-readable symbol name.
pub trait AuidNamer: Send + Sync {
    /// The name of `id`, if known. It goes in a comment after the value, as
    /// Java regxmllib writes it.
    fn name_of(&self, id: &Auid) -> Option<&str>;
}

// ── FragmentBuilder ───────────────────────────────────────────────────────────

/// Converts KLV local sets (MXF header metadata groups) into RegXML XML fragments
/// conforming to SMPTE ST 2001-1 Rules 3–5.
pub struct FragmentBuilder<'dict, R: DefinitionResolver> {
    resolver: &'dict R,
    /// Instance UUID → LocalSet for strong reference resolution.
    sets: HashMap<Auid, LocalSet>,
    handler: std::cell::RefCell<Option<Box<dyn EventHandler>>>,
    auid_namer: Option<Box<dyn AuidNamer>>,
    /// namespace URI → prefix (e.g. REGXML_NS → "reg")
    ns_prefixes: HashMap<String, String>,
    /// InstanceUIDs of the objects written by the current conversion.
    written: HashSet<Auid>,
}

impl<'dict, R: DefinitionResolver> FragmentBuilder<'dict, R> {
    /// A builder that looks definitions up in `resolver`.
    pub fn new(resolver: &'dict R) -> Self {
        let mut ns_prefixes = HashMap::new();
        ns_prefixes.insert(REGXML_NS.to_owned(), REG_PREFIX.to_owned());
        FragmentBuilder {
            resolver,
            sets: HashMap::new(),
            handler: std::cell::RefCell::new(None),
            auid_namer: None,
            ns_prefixes,
            written: HashSet::new(),
        }
    }

    /// Report events to `h`. Without a handler, events are dropped and the
    /// conversion goes on.
    pub fn with_event_handler(mut self, h: Box<dyn EventHandler>) -> Self {
        self.handler = std::cell::RefCell::new(Some(h));
        self
    }

    /// Name the values of extendible enumerations with `n`.
    pub fn with_auid_namer(mut self, n: Box<dyn AuidNamer>) -> Self {
        self.auid_namer = Some(n);
        self
    }

    /// Make `set` available as the target of strong references; `id` is its
    /// InstanceUID. Add every set of the partition before calling
    /// [`from_triplet`](Self::from_triplet).
    pub fn add_set(&mut self, id: Auid, set: LocalSet) {
        self.sets.insert(id, set);
    }

    /// Convert `group` to a RegXML XML fragment, writing to `writer`.
    pub fn from_triplet(
        &mut self,
        group: &LocalSet,
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        let mut visited = HashSet::new();
        self.written.clear();
        self.apply_rule3(group, writer, &mut visited)
    }

    // ── namespace helpers ─────────────────────────────────────────────────────

    /// Return the prefix for `ns`, allocating a new one if needed.
    fn ns_prefix(&mut self, ns: &str) -> String {
        if let Some(p) = self.ns_prefixes.get(ns) {
            return p.clone();
        }
        let prefix = format!("ns{}", self.ns_prefixes.len());
        self.ns_prefixes.insert(ns.to_owned(), prefix.clone());
        prefix
    }

    // ── event helper ──────────────────────────────────────────────────────────

    /// Report `code` (with Java regxmllib's severity for it) to the handler;
    /// an error when the handler aborts.
    fn fire_event(
        &self,
        code: EventCode,
        location: &str,
        reason: &str,
    ) -> Result<(), FragmentError> {
        let ev = FragmentEvent {
            code,
            severity: code.severity(),
            location: location.to_owned(),
            reason: reason.to_owned(),
        };
        if let Some(h) = self.handler.borrow_mut().as_mut() {
            if h.handle(&ev) == EventHandlerDecision::Abort {
                return Err(FragmentError::Fatal(reason.to_owned()));
            }
        }
        Ok(())
    }

    /// Report `code` and keep its reason as a comment in the output, as
    /// Java regxmllib's FragmentBuilder does (addInformativeComment).
    fn report(
        &self,
        writer: &mut Writer<impl Write>,
        code: EventCode,
        location: &str,
        reason: &str,
    ) -> Result<(), FragmentError> {
        self.fire_event(code, location, reason)?;
        writer
            .write_event(Event::Comment(BytesText::from_escaped(
                reason.replace("--", "- -"),
            )))
            .map_err(|e| FragmentError::Xml(e.to_string()))
    }

    // ── Rule 3: Group → XML element ───────────────────────────────────────────

    fn apply_rule3(
        &mut self,
        group: &LocalSet,
        writer: &mut Writer<impl Write>,
        visited: &mut HashSet<Auid>,
    ) -> Result<(), FragmentError> {
        // 1. Resolve class definition.
        // MXF group keys use byte[5]=0x53 (two-byte local set), while the SMPTE
        // Groups register stores class ULs with byte[5]=0x7F (wildcard). Try both.
        let cd = match self.resolver.get_definition(&group.key).or_else(|| {
            normalize_class_key(&group.key)
                .as_ref()
                .and_then(|k| self.resolver.get_definition(k))
        }) {
            Some(Definition::Class(c)) => c.clone(),
            _ => {
                self.fire_event(
                    EventCode::UnknownGroup,
                    "",
                    &format!("Unknown Group UL {}", group.key),
                )?;
                return Ok(());
            }
        };
        if let (Some(file), Some(reg)) = (group.key.as_ul(), cd.identification.as_ul()) {
            if file.as_bytes()[7] != reg.as_bytes()[7] {
                self.fire_event(
                    EventCode::VersionByteMismatch,
                    "",
                    &format!(
                        "Group UL {} in file does not have the same version as in the register (0x{:02x})",
                        group.key,
                        reg.as_bytes()[7]
                    ),
                )?;
            }
        }

        // 2. Find InstanceUID for cycle detection (always INSTANCE_UID_UL key).
        // Use version-normalised comparison: byte 7 may differ between primer and constant.
        let iuid_norm = ul_zero_version(Auid::from_bytes(INSTANCE_UID_UL));
        let instance_uid: Option<Auid> = group
            .items
            .iter()
            .find(|item| ul_zero_version(item.key) == iuid_norm)
            .and_then(|item| {
                if item.value.len() == 16 {
                    let mut b = [0u8; 16];
                    b.copy_from_slice(&item.value);
                    Some(Auid::from_bytes(b))
                } else {
                    None
                }
            });

        // 3. Circular strong-reference detection.
        if let Some(uid) = instance_uid {
            // An InstanceUID is a UUID (ST 377-1 §9.3.1), whatever bit 7 of
            // its first byte is: name it as one in messages.
            let uid_text = instance_uid_text(uid);
            if visited.contains(&uid) {
                self.report(
                    writer,
                    EventCode::CircularStrongReference,
                    &format!("Group {}", cd.symbol),
                    &format!("Circular Strong Reference to Set UID {uid_text}"),
                )?;
                return Ok(());
            }
            // A Strong Reference is one-to-one (ST 377-1:2011 §4.1): an
            // object reached a second time is not written again. Writing it
            // again would let a file of a few kilobytes, each set
            // referencing the next twice, expand to gigabytes.
            if !self.written.insert(uid) {
                return Err(FragmentError::Fatal(format!(
                    "object {uid_text} is the target of more than one strong reference \
                     (ST 377-1:2011 §4.1: a Strong Reference is one-to-one)"
                )));
            }
            visited.insert(uid);
        }

        // 5. Collect all inherited properties of this class.
        let all_props = get_all_members_of(self.resolver, &cd);

        // 6. Find the unique-identifier property value for reg:uid.
        // Per ST 2001-1 §7.2, reg:uid is the value of the property whose
        // PropertyDefinition has is_unique_identifier=true.  For most classes
        // (InterchangeObject → InstanceID is NOT flagged unique in the Groups
        // register) this is absent.  For Package subclasses the PackageID IS
        // flagged, giving a UMID. For EssenceData it gives a UMID too.
        let reg_uid_str: Option<String> = group.items.iter().find_map(|item| {
            let pd = all_props.get(&ul_zero_version(item.key))?;
            if !pd.is_unique_identifier {
                return None;
            }
            // Skip InstanceID itself — it is the fallback cycle-detection key,
            // not the user-facing canonical identifier.
            if ul_zero_version(item.key) == iuid_norm {
                return None;
            }
            self.uid_text(pd, &item.value)
        });

        // 7. Write start element.
        let ns = cd.namespace.clone();
        let prefix = self.ns_prefix(&ns);
        let elem_name = format!("{}:{}", prefix, cd.symbol);

        let mut start = BytesStart::new(elem_name.clone());

        // Declare reg: namespace on every group element (safe, idempotent in XML).
        start.push_attribute(("xmlns:reg", REGXML_NS));
        // Declare the class namespace if different from reg:
        if ns != REGXML_NS {
            start.push_attribute((format!("xmlns:{prefix}").as_str(), ns.as_str()));
        }

        // reg:uid from the class-specific unique-identifier property (if any).
        if let Some(ref uid_str) = reg_uid_str {
            start.push_attribute(("reg:uid", uid_str.as_str()));
        }

        writer
            .write_event(Event::Start(start))
            .map_err(|e| FragmentError::Xml(e.to_string()))?;

        // 7. Write property items.
        for item in &group.items {
            // Look up property using version-normalised key (byte 7 zeroed) so
            // that mismatches between the primer's version byte and the register's
            // version byte do not cause properties to be silently skipped.
            let normalised_key = ul_zero_version(item.key);
            if let Some(pd) = all_props.get(&normalised_key) {
                let pd = pd.clone();
                if let (Some(file), Some(reg)) = (item.key.as_ul(), pd.identification.as_ul()) {
                    if file.as_bytes()[7] != reg.as_bytes()[7] {
                        self.fire_event(
                            EventCode::VersionByteMismatch,
                            &format!("Group {}", cd.symbol),
                            &format!(
                                "Property UL {} in file does not have the same version as in the register (0x{:02x})",
                                item.key,
                                reg.as_bytes()[7]
                            ),
                        )?;
                    }
                }
                self.apply_rule4(&pd, &item.value, writer, visited)?;
            } else {
                self.fire_event(
                    EventCode::UnknownProperty,
                    &format!("Group {}", cd.symbol),
                    &format!("Unknown property {}", key_text(&item.key)),
                )?;
                // The value of the dark property, as Java's FragmentBuilder
                // keeps it: a comment in the group's element.
                let comment = format!(
                    "Unknown property\nKey: {}\nData: {}",
                    key_text(&item.key),
                    hex_bytes_compact(&item.value)
                );
                writer
                    .write_event(Event::Comment(BytesText::from_escaped(comment)))
                    .map_err(|e| FragmentError::Xml(e.to_string()))?;
            }
        }

        // 8. End element.
        writer
            .write_event(Event::End(BytesEnd::new(elem_name)))
            .map_err(|e| FragmentError::Xml(e.to_string()))?;

        // 9. Remove from visited set.
        if let Some(uid) = instance_uid {
            visited.remove(&uid);
        }

        Ok(())
    }

    // ── Rule 4: Property item ─────────────────────────────────────────────────

    fn apply_rule4(
        &mut self,
        pd: &PropertyDefinition,
        data: &[u8],
        writer: &mut Writer<impl Write>,
        visited: &mut HashSet<Auid>,
    ) -> Result<(), FragmentError> {
        // Special case: LinkedGenerationID / GenerationID / ApplicationProductID
        // are UUID-typed but should be emitted as urn:uuid: text nodes.
        let prop_ul = Auid::from_bytes(LINKED_GENERATION_ID_UL);
        let gen_ul = Auid::from_bytes(GENERATION_ID_UL);
        let app_ul = Auid::from_bytes(APPLICATION_PRODUCT_ID_UL);
        let prim_ul = Auid::from_bytes(PRIMARY_PACKAGE_UL);

        let is_uuid_override = pd.identification == prop_ul
            || pd.identification == gen_ul
            || pd.identification == app_ul;

        // Resolve type definition.
        let type_def = match self.resolver.get_definition(&pd.property_type) {
            Some(Definition::Type(td)) => td.clone(),
            _ => {
                // Unknown type: the element with a comment and no value, as
                // in Java FragmentBuilder applyRule4.
                let ns = pd.namespace.clone();
                let prefix = self.ns_prefix(&ns);
                let elem_name = format!("{}:{}", prefix, pd.symbol);
                writer
                    .write_event(Event::Start(BytesStart::new(elem_name.clone())))
                    .map_err(|e| FragmentError::Xml(e.to_string()))?;
                self.report(
                    writer,
                    EventCode::UnknownType,
                    &format!("Property {}", pd.symbol),
                    &format!("Type {} not found", pd.property_type),
                )?;
                writer
                    .write_event(Event::End(BytesEnd::new(elem_name)))
                    .map_err(|e| FragmentError::Xml(e.to_string()))?;
                return Ok(());
            }
        };

        // Prepare element name.
        let ns = pd.namespace.clone();
        let prefix = self.ns_prefix(&ns);
        let elem_name = format!("{}:{}", prefix, pd.symbol);

        // Write start element.
        let mut start = BytesStart::new(elem_name.clone());
        if ns != REGXML_NS {
            start.push_attribute((format!("xmlns:{prefix}").as_str(), ns.as_str()));
        }
        if !is_uuid_override
            && ul_zero_version(pd.identification)
                != ul_zero_version(Auid::from_bytes(BYTE_ORDER_UL))
        {
            for (k, v) in self.value_attrs(&type_def, data) {
                start.push_attribute((k, v.as_str()));
            }
        }
        // No reg:type attribute — not emitted per ST 2001-1 Java reference.
        // PrimaryPackage holds the InstanceUID of the package; its value is the
        // package's PackageID, which the WeakReference rule finds. A package
        // that is not there leaves the element empty with a comment (Java
        // FragmentBuilder applyRule4).
        let missing_package = (ul_zero_version(pd.identification) == ul_zero_version(prim_ul)
            && data.len() == 16)
            .then(|| Auid::from_bytes(data.try_into().expect("16 bytes")))
            .filter(|uid| !self.sets.contains_key(uid));

        writer
            .write_event(Event::Start(start))
            .map_err(|e| FragmentError::Xml(e.to_string()))?;

        // Special case: ByteOrder — emit decoded "BigEndian"/"LittleEndian" string
        // instead of the raw Int16 value, matching Java reference behaviour.
        let bo_norm = ul_zero_version(Auid::from_bytes(BYTE_ORDER_UL));
        if is_uuid_override {
            // Emit 16-byte value as urn:uuid: regardless of declared type.
            let text = if data.len() == 16 {
                let mut b = [0u8; 16];
                b.copy_from_slice(data);
                format_uuid_bytes(&b)
            } else {
                hex_bytes(data)
            };
            writer
                .write_event(Event::Text(text_event(&text)))
                .map_err(|e| FragmentError::Xml(e.to_string()))?;
        } else if ul_zero_version(pd.identification) == bo_norm {
            let text = decode_byte_order(data).unwrap_or_else(|| hex_bytes(data));
            writer
                .write_event(Event::Text(text_event(&text)))
                .map_err(|e| FragmentError::Xml(e.to_string()))?;
            if data == [0x49, 0x49] {
                self.report(
                    writer,
                    EventCode::UnexpectedByteOrder,
                    &format!("Property {}", pd.symbol),
                    "ByteOrder property set to little-endian: either the property is set \
                     incorrectly or the file does not conform to MXF. Processing will \
                     assume a big-endian byte order going forward.",
                )?;
            }
        } else if let Some(uid) = missing_package {
            self.report(
                writer,
                EventCode::MissingPrimaryPackage,
                &format!("Property {}", pd.symbol),
                &format!(
                    "Target Primary Package with Instance UID {} not found",
                    instance_uid_text(uid)
                ),
            )?;
        } else {
            self.apply_rule5(&type_def, data, writer, visited)?;
        }

        writer
            .write_event(Event::End(BytesEnd::new(elem_name)))
            .map_err(|e| FragmentError::Xml(e.to_string()))?;

        Ok(())
    }

    // ── Rule 5: Type dispatch ─────────────────────────────────────────────────

    fn apply_rule5(
        &mut self,
        td: &TypeDefinition,
        data: &[u8],
        writer: &mut Writer<impl Write>,
        visited: &mut HashSet<Auid>,
    ) -> Result<(), FragmentError> {
        // Unwrap Rename chain first to get the base type.
        let base = find_base_definition(self.resolver, td);
        match &base {
            TypeDefinition::Integer(d) => self.rule5_integer(d.size, d.is_signed, data, writer),
            TypeDefinition::Character(d) => self.rule5_character(&d.identification, data, writer),
            TypeDefinition::String(d) => {
                let d = d.clone();
                self.rule5_string(&d, data, writer)
            }
            TypeDefinition::Record(d) => {
                let d = d.clone();
                self.rule5_record(&d, data, writer, visited)
            }
            TypeDefinition::Enumeration(d) => {
                let d = d.clone();
                self.rule5_enumeration(&d, data, writer)
            }
            TypeDefinition::ExtendibleEnumeration(d) => {
                let d = d.clone();
                self.rule5_ext_enumeration(&d, data, writer)
            }
            TypeDefinition::FixedArray(d) => {
                let d = d.clone();
                self.rule5_fixed_array(&d, data, writer, visited)
            }
            TypeDefinition::VariableArray(d) => {
                let d = d.clone();
                self.rule5_variable_array(&d, data, writer, visited)
            }
            TypeDefinition::Set(d) => {
                let d = d.clone();
                self.rule5_set(&d, data, writer, visited)
            }
            TypeDefinition::StrongReference(_) => self.rule5_strong_ref(data, writer, visited),
            TypeDefinition::WeakReference(d) => {
                let d = d.clone();
                self.rule5_weak_ref(&d, data, writer)
            }
            TypeDefinition::Float(d) => self.rule5_float(d.size, data, writer),
            TypeDefinition::LensSerialFloat(_) => self.rule5_lens_serial_float(data, writer),
            TypeDefinition::Indirect(_) => self.rule5_indirect(data, writer, visited),
            TypeDefinition::Opaque(_) => self.rule5_opaque(data, writer),
            TypeDefinition::Stream(_) => self.rule5_stream(data, writer),
            TypeDefinition::Rename(_) => {
                // Should not happen after find_base_definition, but handle gracefully.
                writer
                    .write_event(Event::Text(text_event(&hex_bytes(data))))
                    .map_err(|e| FragmentError::Xml(e.to_string()))
            }
        }
    }

    // ── Rule 5.5: Integer ─────────────────────────────────────────────────────

    fn rule5_integer(
        &self,
        size: u8,
        is_signed: bool,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        // As Java FragmentBuilder applyRule5_6: the type's size is read (a
        // shorter value as far as it goes, with a comment), no bytes is NaN.
        let len = usize::from(size);
        let val = &data[..len.min(data.len())];
        if val.is_empty() || len > 16 {
            write_text(writer, "NaN")?;
            return self.report(writer, EventCode::ValueLengthMismatch, "Integer", "No data");
        }
        let negative = is_signed && val[0] & 0x80 != 0;
        let mut n: i128 = if negative { -1 } else { 0 };
        for b in val {
            n = (n << 8) | i128::from(*b);
        }
        write_text(writer, &n.to_string())?;
        if val.len() != len {
            let reason = format!(
                "Incorrect field length: expected {len} and parsed {}.",
                val.len()
            );
            self.report(writer, EventCode::ValueLengthMismatch, "Integer", &reason)?;
        }
        Ok(())
    }

    // ── Rule 5.1: Character ───────────────────────────────────────────────────

    fn rule5_character(
        &self,
        type_id: &Auid,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        let text = character_text(type_id, data);
        writer
            .write_event(Event::Text(text_event(&text)))
            .map_err(|e| FragmentError::Xml(e.to_string()))
    }

    // ── Rule 5.12: String ─────────────────────────────────────────────────────

    fn rule5_string(
        &self,
        td: &regxml_dict::definition::StringTypeDef,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        let text = string_text(td, data);
        writer
            .write_event(Event::Text(text_event(&text)))
            .map_err(|e| FragmentError::Xml(e.to_string()))
    }

    // ── Rule 5.8: Record ──────────────────────────────────────────────────────

    fn rule5_record(
        &mut self,
        td: &regxml_dict::definition::RecordTypeDef,
        data: &[u8],
        writer: &mut Writer<impl Write>,
        visited: &mut HashSet<Auid>,
    ) -> Result<(), FragmentError> {
        let id_bytes = match td.identification.as_ul().map(Ul::as_bytes) {
            Some(b) => *b,
            None => return self.rule5_record_general(td, data, writer, visited),
        };

        match id_bytes {
            AUID_TYPE_UL => self.rule5_record_auid(data, writer),
            UUID_TYPE_UL => self.rule5_record_uuid(data, writer),
            PACKAGE_ID_TYPE_UL => self.rule5_record_package_id(data, writer),
            RATIONAL_TYPE_UL => self.rule5_record_rational(data, writer),
            DATE_STRUCT_TYPE_UL => self.rule5_record_date(data, writer),
            TIME_STRUCT_TYPE_UL => self.rule5_record_time(data, writer),
            TIME_STAMP_TYPE_UL => self.rule5_record_timestamp(data, writer),
            VERSION_TYPE_UL => self.rule5_record_version(data, writer),
            _ => self.rule5_record_general(td, data, writer, visited),
        }
    }

    /// The text of a unique-identifier property for `reg:uid`: the value as
    /// its element writes it (Java's FragmentBuilder copies the element's
    /// text), so an AUID is a UL or a UUID with its halves swapped back.
    fn uid_text(&self, pd: &PropertyDefinition, value: &[u8]) -> Option<String> {
        let record_id = match self.resolver.get_definition(&pd.property_type) {
            Some(Definition::Type(TypeDefinition::Record(td))) => {
                td.identification.as_ul().map(|u| *u.as_bytes())
            }
            _ => None,
        };
        match (record_id, value.len()) {
            (Some(AUID_TYPE_UL), 16) => {
                let mut b = [0u8; 16];
                b.copy_from_slice(value);
                Some(Auid::from_bytes(b).to_string())
            }
            (_, 32) => Some(format_umid_bytes(value)),
            (_, 16) => Some(format_uuid_bytes(value)),
            _ => None,
        }
    }

    fn rule5_record_auid(
        &self,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        if data.len() < 16 {
            return write_text(writer, &hex_bytes(data));
        }
        let mut b = [0u8; 16];
        b.copy_from_slice(&data[..16]);
        let auid = Auid::from_bytes(b);
        write_text(writer, &auid.to_string())?;
        self.write_label_comment(&auid, writer)
    }

    /// The name of `auid` in the labels, when they give one, as a comment
    /// after the value (Java FragmentBuilder appendCommentWithAUIDName).
    fn write_label_comment(
        &self,
        auid: &Auid,
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        if let Some(name) = self.auid_namer.as_ref().and_then(|n| n.name_of(auid)) {
            writer
                .write_event(Event::Comment(BytesText::new(name)))
                .map_err(|e| FragmentError::Xml(e.to_string()))?;
        }
        Ok(())
    }

    fn rule5_record_uuid(
        &self,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        if data.len() < 16 {
            return write_text(writer, &hex_bytes(data));
        }
        let text = format_uuid_bytes(&data[..16]);
        write_text(writer, &text)
    }

    fn rule5_record_package_id(
        &self,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        // UMID is 32 bytes; format as hex groups (SMPTE ST 330).
        if data.len() < 32 {
            return write_text(writer, &hex_bytes(data));
        }
        // Format as urn:smpte:umid:XXXXXXXX.XXXXXXXX.XXXXXXXX.XXXXXXXX.XXXXXXXX.XXXXXXXX.XXXXXXXX.XXXXXXXX
        let hex: String = data[..32]
            .chunks(4)
            .map(|chunk| {
                format!(
                    "{:02x}{:02x}{:02x}{:02x}",
                    chunk[0], chunk[1], chunk[2], chunk[3]
                )
            })
            .collect::<Vec<_>>()
            .join(".");
        write_text(writer, &format!("urn:smpte:umid:{hex}"))
    }

    fn rule5_record_rational(
        &self,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        if data.len() < 8 {
            return write_text(writer, &hex_bytes(data));
        }
        let num = i32::from_be_bytes([data[0], data[1], data[2], data[3]]);
        let den = i32::from_be_bytes([data[4], data[5], data[6], data[7]]);
        write_text(writer, &format!("{num}/{den}"))
    }

    fn rule5_record_date(
        &self,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        // DateStruct: year(u16) + month(u8) + day(u8)
        if data.len() < 4 {
            return write_text(writer, &hex_bytes(data));
        }
        let year = u16::from_be_bytes([data[0], data[1]]);
        let month = data[2];
        let day = data[3];
        write_text(writer, &format!("{year:04}-{month:02}-{day:02}"))
    }

    fn rule5_record_time(
        &self,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        // TimeStruct: hour(u8) + min(u8) + sec(u8) + frm(u8)
        if data.len() < 4 {
            return write_text(writer, &hex_bytes(data));
        }
        write_text(writer, &iso8601_time(data[0], data[1], data[2], data[3]))
    }

    fn rule5_record_timestamp(
        &self,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        // TimeStamp: DateStruct(4) + TimeStruct(4)
        // TimeStruct fraction is in 1/250 second units → convert to milliseconds.
        if data.len() < 8 {
            return write_text(writer, &hex_bytes(data));
        }
        let year = u16::from_be_bytes([data[0], data[1]]);
        let month = data[2];
        let day = data[3];
        let ts = format!(
            "{year:04}-{month:02}-{day:02}T{}",
            iso8601_time(data[4], data[5], data[6], data[7])
        );
        write_text(writer, &ts)
    }

    fn rule5_record_version(
        &self,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        // VersionType: major(u8) + minor(u8)
        if data.len() < 2 {
            return write_text(writer, &hex_bytes(data));
        }
        write_text(writer, &format!("{}.{}", data[0], data[1]))
    }

    fn rule5_record_general(
        &mut self,
        td: &regxml_dict::definition::RecordTypeDef,
        data: &[u8],
        writer: &mut Writer<impl Write>,
        visited: &mut HashSet<Auid>,
    ) -> Result<(), FragmentError> {
        // Record fields share the record type's namespace (not reg: baseline).
        let field_ns = td.namespace.clone();
        let members = td.members.clone();

        // Walk each field in order, consuming bytes by field type size.
        let mut cursor = 0usize;
        for (i, member) in members.iter().enumerate() {
            let is_last = i == members.len() - 1;

            // Resolve field type to determine its size.
            let field_td = match self.resolver.get_definition(&member.field_type) {
                Some(Definition::Type(t)) => t.clone(),
                _ => break,
            };
            let size = type_size_bytes(&field_td, self.resolver);
            let slice = if is_last {
                // Last field: consume all remaining bytes. This handles cases where
                // encoders write more bytes than the type definition implies (e.g.
                // ProductReleaseType stored as 2 bytes despite UInt8 base type).
                if cursor >= data.len() {
                    break;
                }
                &data[cursor..]
            } else if let Some(s) = size {
                if cursor + s > data.len() {
                    break;
                }
                let sl = &data[cursor..cursor + s];
                cursor += s;
                sl
            } else {
                // Variable-size non-last field: consume remaining bytes and stop.
                let sl = &data[cursor..];
                cursor = data.len();
                sl
            };

            let field_prefix = self.ns_prefix(&field_ns);
            let elem_name = format!("{}:{}", field_prefix, member.name);
            let mut start = BytesStart::new(elem_name.clone());
            if field_ns != REGXML_NS {
                start.push_attribute((format!("xmlns:{field_prefix}").as_str(), field_ns.as_str()));
            }
            for (k, v) in self.value_attrs(&field_td, slice) {
                start.push_attribute((k, v.as_str()));
            }
            writer
                .write_event(Event::Start(start))
                .map_err(|e| FragmentError::Xml(e.to_string()))?;
            self.apply_rule5(&field_td, slice, writer, visited)?;
            writer
                .write_event(Event::End(BytesEnd::new(elem_name)))
                .map_err(|e| FragmentError::Xml(e.to_string()))?;

            if !is_last && size.is_none() {
                break;
            }
        }
        Ok(())
    }

    // ── Rule 5.2: Enumeration ─────────────────────────────────────────────────

    fn rule5_enumeration(
        &self,
        td: &regxml_dict::definition::EnumerationTypeDef,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        match self.enumeration_text(td, data)? {
            Some(text) => write_text(writer, &text),
            None => self.report(
                writer,
                EventCode::UnsupportedEnumType,
                &format!("Enum {}", td.symbol),
                "Enum does not have an Integer base type.",
            ),
        }
    }

    /// The text of an Enumeration value, as Java's FragmentBuilder
    /// (applyRule5_2) writes it: the value is read with the size and
    /// signedness of the enumeration's integer type (two bytes for
    /// ProductReleaseType, listed as UInt8), `UNDEFINED` when no element
    /// has it, `ERROR` when there are no bytes. A Boolean is true for any
    /// value but 0 (ST 377-1). `None`: the enumeration has no integer type.
    fn enumeration_text(
        &self,
        td: &regxml_dict::definition::EnumerationTypeDef,
        data: &[u8],
    ) -> Result<Option<String>, FragmentError> {
        let (size, is_signed) = match self
            .resolver
            .get_definition(&td.element_type)
            .and_then(|d| match d {
                Definition::Type(t) => Some(find_base_definition(self.resolver, t)),
                _ => None,
            }) {
            Some(TypeDefinition::Integer(i)) => (i.size as usize, i.is_signed),
            _ => return Ok(None),
        };
        let id = td.identification.as_ul().map(|u| *u.as_bytes());
        let len = if id == Some(PRODUCT_RELEASE_TYPE_UL) {
            2
        } else {
            size
        };
        let val = &data[..len.min(data.len())];
        let location = format!("Enum {}", td.symbol);
        if val.is_empty() {
            self.fire_event(EventCode::ValueLengthMismatch, &location, "No data")?;
            return Ok(Some("ERROR".into()));
        }
        // Big-endian, sign-extended when signed (Java BigInteger.intValue).
        let negative = is_signed && val[0] & 0x80 != 0;
        let mut n: i64 = if negative { -1 } else { 0 };
        for b in val {
            n = (n << 8) | i64::from(*b);
        }
        let n = i64::from(n as i32);
        let wanted = if id == Some(BOOLEAN_TYPE_UL) {
            i64::from(n != 0)
        } else {
            n
        };
        // Java writes the events' comments, then replaces the content with
        // the text: only the events remain.
        let name = match td.elements.iter().rev().find(|e| e.value == wanted) {
            Some(e) => e.name.clone(),
            None => {
                self.fire_event(
                    EventCode::UnknownEnumValue,
                    &location,
                    &format!("Undefined value {n}"),
                )?;
                return Ok(Some("UNDEFINED".into()));
            }
        };
        if val.len() != len {
            self.fire_event(
                EventCode::ValueLengthMismatch,
                &location,
                &format!(
                    "Incorrect length: expected {len} and received {}",
                    val.len()
                ),
            )?;
        }
        Ok(Some(name))
    }

    // ── Rule 5.2a: ExtendibleEnumeration ─────────────────────────────────────

    fn rule5_ext_enumeration(
        &self,
        _td: &regxml_dict::definition::ExtEnumTypeDef,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        // ExtEnum value is a 16-byte UL.
        if data.len() < 16 {
            return write_text(writer, &hex_bytes(data));
        }
        let mut b = [0u8; 16];
        b.copy_from_slice(&data[..16]);
        let auid = Auid::from_bytes(b);
        // The value is the UL; its name, when the labels give one, follows as
        // a comment (Java FragmentBuilder applyRule5_3: ST 2001-1 has no
        // other place for it, and a symbol is not a valid value).
        write_text(writer, &auid.to_string())?;
        self.write_label_comment(&auid, writer)
    }

    // ── Rule 5.4: FixedArray ──────────────────────────────────────────────────

    fn rule5_fixed_array(
        &mut self,
        td: &regxml_dict::definition::FixedArrayTypeDef,
        data: &[u8],
        writer: &mut Writer<impl Write>,
        visited: &mut HashSet<Auid>,
    ) -> Result<(), FragmentError> {
        // UUID FixedArray special case: render as urn:uuid: string.
        if td.identification.as_ul().map(Ul::as_bytes) == Some(&UUID_TYPE_UL) {
            return self.rule5_record_uuid(data, writer);
        }

        let count = td.element_count as usize;
        if count == 0 || data.is_empty() {
            return Ok(());
        }
        let elem_size = data.len() / count;
        let elem_td = match self.resolver.get_definition(&td.element_type) {
            Some(Definition::Type(t)) => t.clone(),
            _ => return write_text(writer, &hex_bytes(data)),
        };

        // StrongReference array: resolve each element as a strong ref.
        let base_elem = find_base_definition(self.resolver, &elem_td);
        if matches!(base_elem, TypeDefinition::StrongReference(_)) {
            for i in 0..count {
                let slice = &data[i * elem_size..(i + 1) * elem_size];
                self.rule5_strong_ref(slice, writer, visited)?;
            }
            return Ok(());
        }

        // Use the element type's symbol+namespace for the item element name.
        let item_ns = elem_td.namespace().to_owned();
        let item_sym = elem_td.symbol().to_owned();
        let item_prefix = self.ns_prefix(&item_ns);
        let item_tag = format!("{}:{}", item_prefix, item_sym);

        for i in 0..count {
            let slice = &data[i * elem_size..(i + 1) * elem_size];
            let mut item_start = BytesStart::new(item_tag.clone());
            if item_ns != REGXML_NS {
                item_start
                    .push_attribute((format!("xmlns:{item_prefix}").as_str(), item_ns.as_str()));
            }
            for (k, v) in self.value_attrs(&elem_td, slice) {
                item_start.push_attribute((k, v.as_str()));
            }
            writer
                .write_event(Event::Start(item_start))
                .map_err(|e| FragmentError::Xml(e.to_string()))?;
            self.apply_rule5(&elem_td, slice, writer, visited)?;
            writer
                .write_event(Event::End(BytesEnd::new(item_tag.as_str())))
                .map_err(|e| FragmentError::Xml(e.to_string()))?;
        }
        Ok(())
    }

    // ── Rule 5.14: VariableArray ──────────────────────────────────────────────

    fn rule5_variable_array(
        &mut self,
        td: &regxml_dict::definition::VariableArrayTypeDef,
        data: &[u8],
        writer: &mut Writer<impl Write>,
        visited: &mut HashSet<Auid>,
    ) -> Result<(), FragmentError> {
        // VariableArray<UInt8 or Int8>: data is stored as raw bytes (no batch-
        // format header). Emit as compact hex (no separators) matching Java output.
        if let Some(Definition::Type(elem_td)) = self.resolver.get_definition(&td.element_type) {
            let base = find_base_definition(self.resolver, elem_td);
            if let TypeDefinition::Integer(int_def) = &base {
                if int_def.size == 1 {
                    return write_text(writer, &hex_bytes_compact(data));
                }
            }
        }
        self.rule5_batch_or_array(&td.element_type, data, writer, visited)
    }

    // ── Rule 5.10: Set/Batch ──────────────────────────────────────────────────

    fn rule5_set(
        &mut self,
        td: &regxml_dict::definition::SetTypeDef,
        data: &[u8],
        writer: &mut Writer<impl Write>,
        visited: &mut HashSet<Auid>,
    ) -> Result<(), FragmentError> {
        self.rule5_batch_or_array(&td.element_type, data, writer, visited)
    }

    /// Shared batch format parser: u32 count + u32 item_len + N items.
    fn rule5_batch_or_array(
        &mut self,
        elem_type_id: &Auid,
        data: &[u8],
        writer: &mut Writer<impl Write>,
        visited: &mut HashSet<Auid>,
    ) -> Result<(), FragmentError> {
        if data.len() < 8 {
            return write_text(writer, &hex_bytes(data));
        }
        let count = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
        let item_len = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
        let body = &data[8..];

        let item_len = usize::try_from(item_len).unwrap_or(usize::MAX);
        if item_len == 0 {
            return Ok(());
        }
        // Only the items that are present; a larger declared count stops there.
        let count = usize::try_from(count).unwrap_or(usize::MAX);

        let elem_td = match self.resolver.get_definition(elem_type_id) {
            Some(Definition::Type(t)) => t.clone(),
            _ => return write_text(writer, &hex_bytes(data)),
        };

        // StrongReference elements: write referenced objects directly, no item wrapper.
        let base_elem = find_base_definition(self.resolver, &elem_td);
        let is_strong_ref = matches!(base_elem, TypeDefinition::StrongReference(_));

        // For non-strong-ref items, use the element type's symbol+namespace.
        let item_ns = elem_td.namespace().to_owned();
        let item_sym = elem_td.symbol().to_owned();
        let item_prefix = self.ns_prefix(&item_ns);
        let item_tag = format!("{}:{}", item_prefix, item_sym);

        for slice in body.chunks_exact(item_len).take(count) {
            if is_strong_ref {
                self.apply_rule5(&elem_td, slice, writer, visited)?;
            } else {
                let mut item_start = BytesStart::new(item_tag.clone());
                if item_ns != REGXML_NS {
                    item_start.push_attribute((
                        format!("xmlns:{item_prefix}").as_str(),
                        item_ns.as_str(),
                    ));
                }
                for (k, v) in self.value_attrs(&elem_td, slice) {
                    item_start.push_attribute((k, v.as_str()));
                }
                writer
                    .write_event(Event::Start(item_start))
                    .map_err(|e| FragmentError::Xml(e.to_string()))?;
                self.apply_rule5(&elem_td, slice, writer, visited)?;
                writer
                    .write_event(Event::End(BytesEnd::new(item_tag.as_str())))
                    .map_err(|e| FragmentError::Xml(e.to_string()))?;
            }
        }
        Ok(())
    }

    // ── Rule 5.13: StrongReference ────────────────────────────────────────────

    fn rule5_strong_ref(
        &mut self,
        data: &[u8],
        writer: &mut Writer<impl Write>,
        visited: &mut HashSet<Auid>,
    ) -> Result<(), FragmentError> {
        if data.len() < 16 {
            return self.report(
                writer,
                EventCode::ValueLengthMismatch,
                "StrongReference",
                "Value too short",
            );
        }
        let mut b = [0u8; 16];
        b.copy_from_slice(&data[..16]);
        let uid = Auid::from_bytes(b);

        // Clone the target set to avoid borrow conflict with &mut self.
        let target = match self.sets.get(&uid) {
            Some(s) => s.clone(),
            None => {
                let reason = format!(
                    "Strong Reference target {} is not found",
                    instance_uid_text(uid)
                );
                return self.report(
                    writer,
                    EventCode::StrongReferenceNotFound,
                    "StrongReference",
                    &reason,
                );
            }
        };
        self.apply_rule3(&target, writer, visited)
    }

    // ── Rule 5.15: WeakReference ──────────────────────────────────────────────

    fn rule5_weak_ref(
        &self,
        _td: &regxml_dict::definition::WeakReferenceTypeDef,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        // A WeakReference stores the InstanceUID (16 bytes) of the target object.
        // Per ST 2001-1, emit the target's unique-identifier property value (e.g.,
        // PackageID/UMID for Package subclasses), not the raw InstanceUID.
        if data.len() != 16 {
            return write_text(writer, &hex_bytes(data));
        }
        let mut b = [0u8; 16];
        b.copy_from_slice(data);
        let lookup_uid = Auid::from_bytes(b);

        // Try to resolve to the target's unique identifier.
        if let Some(target_set) = self.sets.get(&lookup_uid) {
            let target_set = target_set.clone();
            // Find the class definition for the target.
            let cd = match self.resolver.get_definition(&target_set.key).or_else(|| {
                normalize_class_key(&target_set.key)
                    .as_ref()
                    .and_then(|k| self.resolver.get_definition(k))
            }) {
                Some(Definition::Class(c)) => c.clone(),
                _ => return write_text(writer, &lookup_uid.to_string()),
            };
            let all_props = get_all_members_of(self.resolver, &cd);
            let iuid_norm = ul_zero_version(Auid::from_bytes(INSTANCE_UID_UL));
            // Find the unique-identifier property (not InstanceID).
            let uid_str = target_set.items.iter().find_map(|item| {
                let pd = all_props.get(&ul_zero_version(item.key))?;
                if !pd.is_unique_identifier {
                    return None;
                }
                if ul_zero_version(item.key) == iuid_norm {
                    return None;
                }
                match item.value.len() {
                    32 => Some(format_umid_bytes(&item.value)),
                    16 => {
                        let mut arr = [0u8; 16];
                        arr.copy_from_slice(&item.value);
                        // Use Auid::from_bytes: UL-shaped bytes (bit7=0) → urn:smpte:ul:…
                        Some(Auid::from_bytes(arr).to_string())
                    }
                    _ => None,
                }
            });
            if let Some(s) = uid_str {
                return write_text(writer, &s);
            }
        }

        // Fallback: use Auid::from_bytes so UL-shaped bytes (bit7=0) format as
        // urn:smpte:ul:… and true UUIDs format as urn:uuid:….
        let auid = Auid::from_bytes(b);
        write_text(writer, &auid.to_string())
    }

    // ── Rule 5.alpha: Float ───────────────────────────────────────────────────

    fn rule5_float(
        &self,
        size: u8,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        let text = match (size, data.len()) {
            (2, 2) => {
                let bits = u16::from_be_bytes([data[0], data[1]]);
                let f = half::f16::from_bits(bits);
                format!("{}", f.to_f64())
            }
            (4, 4) => {
                let v = f32::from_be_bytes([data[0], data[1], data[2], data[3]]);
                format!("{v}")
            }
            (8, 8) => {
                let v = f64::from_be_bytes(data[..8].try_into().unwrap());
                format!("{v}")
            }
            _ => hex_bytes(data),
        };
        write_text(writer, &text)
    }

    // ── Rule 5.beta: LensSerialFloat ──────────────────────────────────────────

    fn rule5_lens_serial_float(
        &self,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        // Canon lens serial number float: 32-bit special encoding.
        // Emit as hex for now (format is not publicly documented).
        write_text(writer, &hex_bytes(data))
    }

    // ── Rule 5.6: Indirect ────────────────────────────────────────────────────

    fn rule5_indirect(
        &mut self,
        data: &[u8],
        writer: &mut Writer<impl Write>,
        visited: &mut HashSet<Auid>,
    ) -> Result<(), FragmentError> {
        // Layout: 1 byte byte-order + 16 byte type identifier + value bytes.
        // Byte-order byte: 0x42 ('B') = big-endian, 0x4C ('L') = little-endian.
        if data.len() < 17 {
            return self.report(writer, EventCode::InvalidIdau, "Indirect", "Invalid IDAU");
        }
        let Some((type_def, value, little_endian)) = self.indirect_parts(data) else {
            let reason = format!(
                "No definition found for indirect type {}.",
                Auid::from_bytes(data[1..17].try_into().expect("16 bytes"))
            );
            return self.report(writer, EventCode::UnknownType, "Indirect", &reason);
        };

        // A little-endian value is read in that byte order (Java reads it
        // through a little-endian stream): UTF-16 strings as UTF-16LE, a
        // number (integer, enumeration, float) with its bytes reversed.
        if little_endian {
            let base = find_base_definition(self.resolver, &type_def);
            match &base {
                TypeDefinition::String(_) => {
                    let text = read_characters_utf16le(value, true);
                    return write_text(writer, &text);
                }
                TypeDefinition::Integer(_) | TypeDefinition::Float(_) => {
                    let swapped: Vec<u8> = value.iter().rev().copied().collect();
                    return self.apply_rule5(&type_def, &swapped, writer, visited);
                }
                TypeDefinition::Enumeration(e) => {
                    let size = match self.resolver.get_definition(&e.element_type) {
                        Some(Definition::Type(t)) => match find_base_definition(self.resolver, t) {
                            TypeDefinition::Integer(i) => usize::from(i.size),
                            _ => value.len(),
                        },
                        _ => value.len(),
                    };
                    let mut swapped: Vec<u8> = value[..size.min(value.len())].to_vec();
                    swapped.reverse();
                    return self.apply_rule5(&type_def, &swapped, writer, visited);
                }
                _ => {}
            }
        }

        self.apply_rule5(&type_def, value, writer, visited)
    }

    /// The type, value and byte order (little-endian: true) of an Indirect
    /// value (`data` at least 17 bytes); `None`: its type is not known.
    fn indirect_parts<'d>(&self, data: &'d [u8]) -> Option<(TypeDefinition, &'d [u8], bool)> {
        let byte_order = data[0];
        let value = &data[17..];

        // Resolve type AUID, applying UUID LE byte-swap + half-swap when little-endian.
        // AAF/MXF indirect type bytes are stored as a UUID with byte-order-specific
        // encoding: for LE, the first three UUID fields are individually reversed, then
        // the two 8-byte halves are swapped to recover the standard SMPTE UL byte order.
        let b = &data[1..17];
        let type_bytes: [u8; 16] = if byte_order == 0x4C {
            // UUID-LE swap (reverse groups 0-3, 4-5, 6-7, keep 8-15) then half-swap.
            // Combined: output[0..8] = b[8..16], output[8..12] = b[3..0], etc.
            [
                b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15], b[3], b[2], b[1], b[0], b[5],
                b[4], b[7], b[6],
            ]
        } else {
            // Big-endian: bytes are already in standard UL/UUID format.
            let mut arr = [0u8; 16];
            arr.copy_from_slice(b);
            arr
        };
        let type_auid = Auid::from_bytes(type_bytes);

        match self.resolver.get_definition(&type_auid) {
            Some(Definition::Type(td)) => Some((td.clone(), value, byte_order == 0x4C)),
            _ => None,
        }
    }

    /// The attributes the element of a value of type `td` carries, as
    /// Java's FragmentBuilder sets them: `reg:actualType` on an Indirect
    /// value (the symbol of its type), and on text with characters escaped
    /// as `$#x…;` `reg:escaped="true"`, the name ST 2001-1 (2013, 2015)
    /// gives it (Java writes `reg:escape`).
    fn value_attrs(&self, td: &TypeDefinition, data: &[u8]) -> Vec<(&'static str, String)> {
        let escape = |text: String| {
            if text.contains("$#x") {
                vec![("reg:escaped", "true".to_owned())]
            } else {
                Vec::new()
            }
        };
        match find_base_definition(self.resolver, td) {
            TypeDefinition::Character(d) => escape(character_text(&d.identification, data)),
            TypeDefinition::String(d) => escape(string_text(&d, data)),
            TypeDefinition::Indirect(_) if data.len() >= 17 => {
                let Some((t, value, little_endian)) = self.indirect_parts(data) else {
                    return Vec::new();
                };
                let mut attrs = vec![("reg:actualType", t.symbol().to_owned())];
                let inner = if little_endian
                    && matches!(
                        find_base_definition(self.resolver, &t),
                        TypeDefinition::String(_)
                    ) {
                    escape(read_characters_utf16le(value, true))
                } else {
                    self.value_attrs(&t, value)
                };
                attrs.extend(inner.into_iter().filter(|(k, _)| *k == "reg:escaped"));
                attrs
            }
            _ => Vec::new(),
        }
    }

    // ── Rule 5.7: Opaque ──────────────────────────────────────────────────────

    fn rule5_opaque(
        &self,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        write_text(writer, &hex_bytes(data))
    }

    // ── Rule 5.11: Stream ─────────────────────────────────────────────────────

    fn rule5_stream(
        &self,
        data: &[u8],
        writer: &mut Writer<impl Write>,
    ) -> Result<(), FragmentError> {
        write_text(writer, &hex_bytes(data))
    }

    // ── Utility: write a simple tag with text content ─────────────────────────
}

// ── Free helper functions ─────────────────────────────────────────────────────

/// Recursively collect all properties of a class including inherited ones.
///
/// The returned map is keyed by **version-normalised** property AUIDs (byte 7
/// of the UL zeroed) so that lookups from the MXF primer succeed even when
/// the primer uses a different version byte than the SMPTE register.
fn get_all_members_of<R: DefinitionResolver>(
    resolver: &R,
    cd: &ClassDefinition,
) -> HashMap<Auid, PropertyDefinition> {
    let mut result = HashMap::new();
    // Parent class members first (so child overrides parent).
    if let Some(parent_id) = cd.parent_class {
        if let Some(Definition::Class(parent)) = resolver.get_definition(&parent_id) {
            let parent = parent.clone();
            result.extend(get_all_members_of(resolver, &parent));
        }
    }
    // Own members — keyed by version-normalised AUID.
    for member_id in resolver.get_members_of(cd) {
        if let Some(Definition::Property(pd)) = resolver.get_definition(&member_id) {
            result.insert(ul_zero_version(member_id), pd.clone());
        }
    }
    result
}

/// Normalise a property AUID for version-agnostic lookup.
///
/// SMPTE UL byte 7 is the version/revision byte and differs between the value
/// stored in the MXF primer and the value in the SMPTE register. Zero it out
/// so that `HashMap` lookups succeed regardless of which version byte is used.
fn ul_zero_version(auid: Auid) -> Auid {
    match auid {
        Auid::Ul(ul) => {
            let mut bytes = *ul.as_bytes();
            bytes[7] = 0;
            Auid::Ul(Ul::from_bytes(bytes))
        }
        other => other,
    }
}

/// Unwrap a Rename chain to reach the base TypeDefinition.
fn find_base_definition<R: DefinitionResolver>(
    resolver: &R,
    td: &TypeDefinition,
) -> TypeDefinition {
    let mut current = td.clone();
    // Guard against infinite loops.
    for _ in 0..32 {
        if let TypeDefinition::Rename(r) = &current {
            match resolver.get_definition(&r.renamed_type) {
                Some(Definition::Type(base)) => current = base.clone(),
                _ => break,
            }
        } else {
            break;
        }
    }
    current
}

/// Return the fixed byte-size of a type definition, or None for variable-size.
fn type_size_bytes<R: DefinitionResolver>(td: &TypeDefinition, resolver: &R) -> Option<usize> {
    match td {
        TypeDefinition::Integer(d) => Some(d.size as usize),
        TypeDefinition::Float(d) => Some(d.size as usize),
        TypeDefinition::Character(_) => Some(2), // UTF-16 char
        TypeDefinition::StrongReference(_) => Some(16),
        TypeDefinition::WeakReference(_) => Some(16),
        TypeDefinition::Rename(r) => {
            let base = match resolver.get_definition(&r.renamed_type) {
                Some(Definition::Type(t)) => t.clone(),
                _ => return None,
            };
            type_size_bytes(&base, resolver)
        }
        TypeDefinition::Record(r) => {
            let total: Option<usize> = r.members.iter().try_fold(0usize, |acc, m| {
                let member_td = resolver.get_definition(&m.field_type)?;
                if let Definition::Type(t) = member_td {
                    let s = type_size_bytes(t, resolver)?;
                    Some(acc + s)
                } else {
                    None
                }
            });
            total
        }
        TypeDefinition::FixedArray(fa) => {
            let elem_td = match resolver.get_definition(&fa.element_type) {
                Some(Definition::Type(t)) => t.clone(),
                _ => return None,
            };
            type_size_bytes(&elem_td, resolver).map(|s| s * fa.element_count as usize)
        }
        TypeDefinition::Enumeration(e) => {
            let base_td = match resolver.get_definition(&e.element_type) {
                Some(Definition::Type(t)) => t.clone(),
                _ => return None,
            };
            type_size_bytes(&base_td, resolver)
        }
        _ => None,
    }
}

/// Decode a ByteOrder property value (u16 big-endian) to "BigEndian" / "LittleEndian".
fn decode_byte_order(data: &[u8]) -> Option<String> {
    if data.len() < 2 {
        return None;
    }
    let v = u16::from_be_bytes([data[0], data[1]]);
    match v {
        0x4D4D => Some("BigEndian".to_owned()),    // "MM"
        0x4949 => Some("LittleEndian".to_owned()), // "II"
        _ => None,
    }
}

/// Format 16 raw bytes as a `urn:uuid:xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx` string.
fn format_uuid_bytes(b: &[u8]) -> String {
    format!(
        "urn:uuid:{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
    )
}

/// Format 32 raw bytes as a `urn:smpte:umid:XXXXXXXX.XXXXXXXX.…` string.
fn format_umid_bytes(b: &[u8]) -> String {
    let hex: String = b[..32]
        .chunks(4)
        .map(|chunk| {
            format!(
                "{:02x}{:02x}{:02x}{:02x}",
                chunk[0], chunk[1], chunk[2], chunk[3]
            )
        })
        .collect::<Vec<_>>()
        .join(".");
    format!("urn:smpte:umid:{hex}")
}

/// Normalize a group key for dictionary lookup.
///
/// MXF local set group keys encode the payload type in byte[5] (e.g. `0x53` for
/// two-byte tag + two-byte length). The SMPTE Groups register uses `0x7F`
/// (unspecified) for the same byte. When the exact AUID lookup fails, try with
/// byte[5] set to `0x7F` to match the registry form.
fn normalize_class_key(auid: &Auid) -> Option<Auid> {
    let ul = auid.as_ul()?;
    let mut bytes = *ul.as_bytes();
    // Only normalize if it looks like a group key (byte[4] == 0x02).
    if bytes[4] != 0x02 {
        return None;
    }
    if bytes[5] == 0x7F {
        return None; // already canonical
    }
    bytes[5] = 0x7F;
    Some(Auid::Ul(Ul::from_bytes(bytes)))
}

/// Hex-encode all bytes with space separators (used for unknown/opaque values).
fn hex_bytes(data: &[u8]) -> String {
    data.iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Hex-encode all bytes without separators (used for raw byte arrays such as DataValue).
/// A local set key as Java's AUID writes it: a key whose first bit is set
/// is a UUID (stored with its halves swapped), whatever variant the primer
/// lookup gave it.
fn key_text(key: &Auid) -> String {
    match key {
        Auid::Ul(ul) => Auid::from_bytes(*ul.as_bytes()).to_string(),
        other => other.to_string(),
    }
}

fn hex_bytes_compact(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

/// Apply ST 2001-1 §8.2.4 escape: a character outside the set XML text
/// can carry as is becomes `$#xH;`, `$` included so that the escape reads
/// back unambiguously. The set is that of the Java reference (TAB, LF,
/// U+0020–U+0023 and from U+0025 up); hex digits lowercase without leading
/// zeros (`$#x1;`).
fn st2001_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        let c = ch as u32;
        if c == 0x09 || c == 0x0A || (0x20..=0x23).contains(&c) || c >= 0x25 {
            out.push(ch);
        } else {
            out.push_str(&format!("$#x{c:x};"));
        }
    }
    out
}

/// A TimeStruct as Java's FragmentBuilder writes it: `HH:MM:SS[.mmm]Z`,
/// the fraction in units of 4 ms (ST 377-1; ST 2001-1 reads it otherwise).
fn iso8601_time(hour: u8, minute: u8, second: u8, fraction: u8) -> String {
    let millis = u32::from(fraction) * 4;
    if millis == 0 {
        format!("{hour:02}:{minute:02}:{second:02}Z")
    } else {
        format!("{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
    }
}

/// The text of a Character value of type `type_id`.
fn character_text(type_id: &Auid, data: &[u8]) -> String {
    if type_id.as_ul().map(Ul::as_bytes) == Some(&CHARACTER_TYPE_UL) {
        read_characters_utf16be(data, false)
    } else if type_id.as_ul().map(Ul::as_bytes) == Some(&CHAR_TYPE_UL) {
        read_characters_ascii(data, false)
    } else {
        // UTF8Character or unknown → UTF-8
        read_characters_utf8(data, false)
    }
}

/// The text of a String value of type `td`.
fn string_text(td: &regxml_dict::definition::StringTypeDef, data: &[u8]) -> String {
    match td.element_type.as_ul().map(Ul::as_bytes).copied() {
        Some(b) if b == CHAR_TYPE_UL => read_characters_ascii(data, true),
        Some(b) if b == UTF8_CHARACTER_TYPE_UL => read_characters_utf8(data, true),
        // Default: UTF-16BE (covers CHARACTER_TYPE_UL and unknown)
        _ => read_characters_utf16be(data, true),
    }
}

/// Read UTF-16BE bytes as a string; `strip_nul`: the text ends at the first
/// NUL, as in the Java reference.
fn read_characters_utf16be(data: &[u8], strip_nul: bool) -> String {
    if data.len() % 2 != 0 {
        return hex_bytes(data);
    }
    let (decoded, _, had_errors) = encoding_rs::UTF_16BE.decode(data);
    if had_errors {
        return hex_bytes(data);
    }
    let s = if strip_nul {
        decoded.split('\0').next().unwrap_or_default().to_owned()
    } else {
        decoded.into_owned()
    };
    st2001_escape(&s)
}

fn read_characters_utf16le(data: &[u8], strip_nul: bool) -> String {
    if data.len() % 2 != 0 {
        return hex_bytes(data);
    }
    let (decoded, _, had_errors) = encoding_rs::UTF_16LE.decode(data);
    if had_errors {
        return hex_bytes(data);
    }
    let s = if strip_nul {
        decoded.split('\0').next().unwrap_or_default().to_owned()
    } else {
        decoded.into_owned()
    };
    st2001_escape(&s)
}

/// Read US-ASCII bytes as a string.
fn read_characters_ascii(data: &[u8], strip_nul: bool) -> String {
    let s: String = data
        .iter()
        .take_while(|&&b| !strip_nul || b != 0)
        .map(|&b| if b < 0x80 { b as char } else { '?' })
        .collect();
    st2001_escape(&s)
}

/// Read UTF-8 bytes as a string.
fn read_characters_utf8(data: &[u8], strip_nul: bool) -> String {
    // Invalid sequences become U+FFFD, as with Java's InputStreamReader.
    let s = String::from_utf8_lossy(data);
    let s = if strip_nul {
        s.split('\0').next().unwrap_or_default()
    } else {
        &s
    };
    st2001_escape(s)
}

/// A text event for `text`, with `<`, `>`, `&`, `'` and `"` escaped.
///
/// quick-xml's `BytesText::new` also escapes a carriage return as `&#13;`
/// since 0.38; this keeps the output byte for byte as before, with a
/// carriage return written as itself.
fn text_event(text: &str) -> BytesText<'static> {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '\'' => out.push_str("&apos;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    BytesText::from_escaped(out)
}

/// Write a text node to the writer.
fn write_text(writer: &mut Writer<impl Write>, text: &str) -> Result<(), FragmentError> {
    writer
        .write_event(Event::Text(text_event(text)))
        .map_err(|e| FragmentError::Xml(e.to_string()))
}

/// An InstanceUID as `urn:uuid:…` text: its 16 bytes in the order they are
/// stored, whether [`Auid::from_bytes`] read them as a UL or a UUID.
fn instance_uid_text(uid: Auid) -> String {
    let bytes = match uid {
        Auid::Ul(ul) => *ul.as_bytes(),
        // `from_bytes_mxf` swapped the halves: swap them back.
        Auid::Uuid(u) => {
            let b = u.as_inner().as_bytes();
            let mut stored = [0u8; 16];
            stored[..8].copy_from_slice(&b[8..]);
            stored[8..].copy_from_slice(&b[..8]);
            stored
        }
    };
    format!("urn:uuid:{}", smpte_types::Uuid::from_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An InstanceUID is named as a UUID whichever way bit 7 of its first
    /// byte reads, and with its bytes in the order they are stored.
    #[test]
    fn instance_uid_text_is_the_stored_uuid() {
        let low = [
            0x6d, 0x23, 0x5e, 0xe6, 0xc1, 0x26, 0x45, 0x42, 0x9d, 0x2f, 0x2e, 0x79, 0x90, 0x48,
            0xc5, 0x02,
        ];
        assert_eq!(
            instance_uid_text(Auid::from_bytes(low)),
            "urn:uuid:6d235ee6-c126-4542-9d2f-2e799048c502"
        );
        let mut high = low;
        high[0] = 0xed;
        assert_eq!(
            instance_uid_text(Auid::from_bytes(high)),
            "urn:uuid:ed235ee6-c126-4542-9d2f-2e799048c502"
        );
    }

    fn written(text: &str) -> String {
        let mut w = Writer::new(Vec::new());
        write_text(&mut w, text).unwrap();
        String::from_utf8(w.into_inner()).unwrap()
    }

    #[test]
    fn text_escapes_markup_characters() {
        assert_eq!(written(r#"a<b>c&d'e"f"#), "a&lt;b&gt;c&amp;d&apos;e&quot;f");
    }

    #[test]
    fn text_keeps_whitespace_and_carriage_return() {
        assert_eq!(written("a\tb\nc\rd"), "a\tb\nc\rd");
    }

    #[test]
    fn text_keeps_st2001_escapes_and_non_ascii() {
        assert_eq!(written("$#x1; caf\u{e9}"), "$#x1; caf\u{e9}");
    }
}

#[cfg(test)]
mod batch_tests {
    use regxml_dict::definition::IntegerTypeDef;

    use super::*;

    const UINT32: [u8; 16] = [
        0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x00, 0x00, 0x00,
        0x00,
    ];

    struct OneType(Definition);

    impl DefinitionResolver for OneType {
        fn get_definition(&self, id: &Auid) -> Option<&Definition> {
            (*id == Auid::from_bytes(UINT32)).then_some(&self.0)
        }
        fn get_subclasses_of(&self, _: &ClassDefinition) -> Vec<Auid> {
            Vec::new()
        }
        fn get_members_of(&self, _: &ClassDefinition) -> Vec<Auid> {
            Vec::new()
        }
    }

    fn resolver() -> OneType {
        OneType(Definition::Type(TypeDefinition::Integer(IntegerTypeDef {
            identification: Auid::from_bytes(UINT32),
            symbol: "UInt32".into(),
            namespace: REGXML_NS.into(),
            size: 4,
            is_signed: false,
        })))
    }

    /// Batch of UInt32 with the given header and the values 7, 8, ... behind it.
    fn batch_xml(count: u32, item_len: u32, items: u32) -> String {
        let mut data = Vec::new();
        data.extend(count.to_be_bytes());
        data.extend(item_len.to_be_bytes());
        for i in 0..items {
            data.extend((7 + i).to_be_bytes());
        }
        let resolver = resolver();
        let mut builder = FragmentBuilder::new(&resolver);
        let mut w = Writer::new(Vec::new());
        builder
            .rule5_batch_or_array(
                &Auid::from_bytes(UINT32),
                &data,
                &mut w,
                &mut HashSet::new(),
            )
            .unwrap();
        String::from_utf8(w.into_inner()).unwrap()
    }

    #[test]
    fn writes_each_item() {
        assert_eq!(
            batch_xml(2, 4, 2),
            "<reg:UInt32>7</reg:UInt32><reg:UInt32>8</reg:UInt32>"
        );
    }

    #[test]
    fn a_huge_count_writes_only_the_items_present() {
        assert_eq!(
            batch_xml(u32::MAX, 4, 2),
            "<reg:UInt32>7</reg:UInt32><reg:UInt32>8</reg:UInt32>"
        );
        assert_eq!(
            batch_xml(3, 4, 2),
            "<reg:UInt32>7</reg:UInt32><reg:UInt32>8</reg:UInt32>"
        );
    }

    #[test]
    fn a_huge_item_length_writes_nothing() {
        assert_eq!(batch_xml(1, u32::MAX, 2), "");
    }
}

#[cfg(test)]
mod value_tests {
    use std::collections::HashMap;

    use regxml_dict::definition::{EnumerationElement, EnumerationTypeDef, IntegerTypeDef};

    use super::*;

    fn ul(last: u8, b11: u8) -> Auid {
        Auid::from_bytes([
            0x06, 0x0E, 0x2B, 0x34, 0x01, 0x04, 0x01, 0x01, 0x0f, 0x0f, b11, last, 0, 0, 0, 0,
        ])
    }

    struct Types(HashMap<Auid, Definition>);

    impl DefinitionResolver for Types {
        fn get_definition(&self, id: &Auid) -> Option<&Definition> {
            self.0.get(id)
        }
        fn get_subclasses_of(&self, _: &ClassDefinition) -> Vec<Auid> {
            Vec::new()
        }
        fn get_members_of(&self, _: &ClassDefinition) -> Vec<Auid> {
            Vec::new()
        }
    }

    fn int(id: Auid, size: u8, is_signed: bool) -> (Auid, Definition) {
        let d = TypeDefinition::Integer(IntegerTypeDef {
            identification: id,
            symbol: format!("Int{size}{is_signed}"),
            namespace: REGXML_NS.into(),
            size,
            is_signed,
        });
        (id, Definition::Type(d))
    }

    fn enumeration(id: Auid, element_type: Auid, elements: &[(&str, i64)]) -> EnumerationTypeDef {
        EnumerationTypeDef {
            identification: id,
            symbol: "E".into(),
            namespace: REGXML_NS.into(),
            element_type,
            elements: elements
                .iter()
                .map(|(n, v)| EnumerationElement {
                    name: (*n).into(),
                    value: *v,
                })
                .collect(),
        }
    }

    const UINT8: (u8, u8) = (1, 1);
    const INT8: (u8, u8) = (1, 2);
    const UINT32: (u8, u8) = (3, 1);

    fn types() -> Types {
        Types(HashMap::from([
            int(ul(UINT8.0, UINT8.1), 1, false),
            int(ul(INT8.0, INT8.1), 1, true),
            int(ul(UINT32.0, UINT32.1), 4, false),
        ]))
    }

    fn enum_xml(td: &EnumerationTypeDef, data: &[u8]) -> String {
        let types = types();
        let builder = FragmentBuilder::new(&types);
        let mut w = Writer::new(Vec::new());
        builder.rule5_enumeration(td, data, &mut w).unwrap();
        String::from_utf8(w.into_inner()).unwrap()
    }

    fn u8_enum() -> EnumerationTypeDef {
        enumeration(
            ul(9, 9),
            ul(UINT8.0, UINT8.1),
            &[("Zero", 0), ("One", 1), ("Max", 255)],
        )
    }

    /// The value is read with the size and signedness of the enumeration's
    /// integer type (Java FragmentBuilder applyRule5_2).
    #[test]
    fn an_enumeration_reads_its_integer_type() {
        assert_eq!(enum_xml(&u8_enum(), &[1]), "One");
        assert_eq!(enum_xml(&u8_enum(), &[0xff]), "Max");
        let signed = enumeration(ul(9, 9), ul(INT8.0, INT8.1), &[("Minus", -1)]);
        assert_eq!(enum_xml(&signed, &[0xff]), "Minus");
        // Only the type's size is read.
        assert_eq!(enum_xml(&u8_enum(), &[1, 0]), "One");
    }

    #[test]
    fn an_unknown_enumeration_value_is_undefined_and_no_data_an_error() {
        assert_eq!(enum_xml(&u8_enum(), &[7]), "UNDEFINED");
        assert_eq!(enum_xml(&u8_enum(), &[]), "ERROR");
    }

    /// ST 377-1: a Boolean is true for any value other than 0. (Java means
    /// to do this but compares the element type with Boolean, which is
    /// UInt8, so it writes UNDEFINED.)
    #[test]
    fn a_boolean_is_true_for_any_value_but_zero() {
        let boolean = enumeration(
            Auid::from_bytes(BOOLEAN_TYPE_UL),
            ul(UINT8.0, UINT8.1),
            &[("False", 0), ("True", 1)],
        );
        assert_eq!(enum_xml(&boolean, &[0]), "False");
        assert_eq!(enum_xml(&boolean, &[2]), "True");
    }

    /// ProductReleaseType is listed as a UInt8 enumeration but encoded in
    /// two bytes (Java FragmentBuilder).
    #[test]
    fn product_release_type_is_read_as_two_bytes() {
        let prt = enumeration(
            Auid::from_bytes(PRODUCT_RELEASE_TYPE_UL),
            ul(UINT8.0, UINT8.1),
            &[("Released", 3)],
        );
        assert_eq!(enum_xml(&prt, &[0, 3]), "Released");
    }

    /// The events a builder reported.
    #[derive(Clone, Default)]
    struct Events(std::sync::Arc<std::sync::Mutex<Vec<FragmentEvent>>>);

    impl EventHandler for Events {
        fn handle(&mut self, event: &FragmentEvent) -> EventHandlerDecision {
            self.0.lock().unwrap().push(event.clone());
            EventHandlerDecision::Continue
        }
    }

    impl Events {
        fn codes(&self) -> Vec<EventCode> {
            self.0.lock().unwrap().iter().map(|e| e.code).collect()
        }
    }

    /// The output of `f` on a builder with an event handler, and the events.
    fn with_events(
        f: impl FnOnce(&mut FragmentBuilder<'_, Types>, &mut Writer<Vec<u8>>),
    ) -> (String, Vec<EventCode>) {
        let types = types();
        let events = Events::default();
        let mut builder = FragmentBuilder::new(&types).with_event_handler(Box::new(events.clone()));
        let mut w = Writer::new(Vec::new());
        f(&mut builder, &mut w);
        (String::from_utf8(w.into_inner()).unwrap(), events.codes())
    }

    /// Java FragmentBuilder applyRule5_6: a short integer is read as far as
    /// it goes, with a comment; no bytes is NaN.
    #[test]
    fn a_short_integer_is_read_with_a_comment() {
        let (xml, codes) = with_events(|b, w| b.rule5_integer(4, false, &[0, 5], w).unwrap());
        assert_eq!(
            xml,
            "5<!--Incorrect field length: expected 4 and parsed 2.-->"
        );
        assert_eq!(codes, [EventCode::ValueLengthMismatch]);
        let (xml, _) = with_events(|b, w| b.rule5_integer(2, true, &[], w).unwrap());
        assert_eq!(xml, "NaN<!--No data-->");
        let (xml, codes) = with_events(|b, w| b.rule5_integer(1, true, &[0xff, 7], w).unwrap());
        assert_eq!((xml.as_str(), codes.len()), ("-1", 0));
    }

    /// An unknown enumeration value is reported; Java's comment is lost when
    /// it writes the text, so the output is the text alone.
    #[test]
    fn an_unknown_enumeration_value_is_reported() {
        let (xml, codes) = with_events(|b, w| b.rule5_enumeration(&u8_enum(), &[7], w).unwrap());
        assert_eq!(xml, "UNDEFINED");
        assert_eq!(codes, [EventCode::UnknownEnumValue]);
    }

    #[test]
    fn an_indirect_value_without_its_type_is_reported() {
        let (xml, codes) = with_events(|b, w| {
            b.rule5_indirect(&[0x42, 1, 2], w, &mut HashSet::new())
                .unwrap()
        });
        assert_eq!(xml, "<!--Invalid IDAU-->");
        assert_eq!(codes, [EventCode::InvalidIdau]);
        // Big-endian, a type no dictionary has, a value.
        let mut data = vec![0x42];
        data.extend([0xee; 16]);
        data.extend([0, 0]);
        let (xml, codes) =
            with_events(|b, w| b.rule5_indirect(&data, w, &mut HashSet::new()).unwrap());
        assert!(
            xml.starts_with("<!--No definition found for indirect type "),
            "{xml}"
        );
        assert_eq!(codes, [EventCode::UnknownType]);
    }

    /// The bytes of an Indirect value's type in little-endian order: the
    /// inverse of the swap `indirect_parts` undoes.
    fn le_type(t: Auid) -> [u8; 16] {
        let t = *t.as_ul().unwrap().as_bytes();
        let mut b = [0u8; 16];
        b[8..].copy_from_slice(&t[..8]);
        b[..4].copy_from_slice(&[t[11], t[10], t[9], t[8]]);
        b[4..6].copy_from_slice(&[t[13], t[12]]);
        b[6..8].copy_from_slice(&[t[15], t[14]]);
        b
    }

    /// A little-endian Indirect number is read in that byte order.
    #[test]
    fn a_little_endian_indirect_number_is_read_little_endian() {
        let mut data = vec![0x4C];
        data.extend(le_type(ul(UINT32.0, UINT32.1)));
        data.extend(7u32.to_le_bytes());
        let (xml, codes) =
            with_events(|b, w| b.rule5_indirect(&data, w, &mut HashSet::new()).unwrap());
        assert_eq!((xml.as_str(), codes.len()), ("7", 0));
    }

    /// Invalid UTF-8 is replaced by U+FFFD, as Java's InputStreamReader does.
    #[test]
    fn invalid_utf8_is_replaced() {
        assert_eq!(read_characters_utf8(b"a\xffb", true), "a\u{fffd}b");
    }

    fn time_xml(data: &[u8]) -> String {
        let types = types();
        let builder = FragmentBuilder::new(&types);
        let mut w = Writer::new(Vec::new());
        builder.rule5_record_time(data, &mut w).unwrap();
        String::from_utf8(w.into_inner()).unwrap()
    }

    /// The fraction of a TimeStruct is in units of 4 ms (ST 377-1), written
    /// as milliseconds, with a Z, as the time of a TimeStamp.
    #[test]
    fn a_time_struct_is_an_iso_8601_time() {
        assert_eq!(time_xml(&[10, 20, 30, 0]), "10:20:30Z");
        assert_eq!(time_xml(&[10, 20, 30, 25]), "10:20:30.100Z");
    }
}
