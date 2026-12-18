use smpte_types::Auid;

use crate::definition::{ClassDefinition, Definition};

/// Trait for looking up SMPTE metadata definitions by AUID (ST 2001-1 §7).
pub trait DefinitionResolver {
    /// The definition identified by `id`. The implementations in this crate
    /// ignore the version byte of a UL and, in the key of a class, byte 6
    /// (how the set is coded), as Java regxmllib does.
    fn get_definition(&self, id: &Auid) -> Option<&Definition>;
    /// The classes whose parent is `class` (direct subclasses only).
    fn get_subclasses_of(&self, class: &ClassDefinition) -> Vec<Auid>;
    /// The properties that are members of `class` itself, not of its parents.
    fn get_members_of(&self, class: &ClassDefinition) -> Vec<Auid>;
}
