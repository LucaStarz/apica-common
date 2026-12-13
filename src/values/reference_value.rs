use crate::values::TypeValue;
use crate::values::dict_value::DictKey;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceValue {
    pub index: Option<u32>,
    pub r#type: TypeValue,
    /// Steps followed from the referenced slot, outermost first: a reference to
    /// `v.position.x` designates the slot of `v` with the path `[position, x]`.
    pub path: Vec<ReferenceStep>,
}

/// A step from a value to one it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReferenceStep {
    /// Attribute of an instance.
    Field(u16),
    /// Element of a list.
    Item(usize),
    /// Value of a dict.
    Key(DictKey),
}
