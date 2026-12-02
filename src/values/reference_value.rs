use crate::values::TypeValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceValue {
    pub index: Option<u32>,
    pub r#type: TypeValue,
    /// Fields followed from the referenced slot, outermost first: a reference to
    /// `v.position.x` designates the slot of `v` with the path `[position, x]`.
    pub path: Vec<u16>,
}