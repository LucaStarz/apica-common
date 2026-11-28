use crate::values::TypeValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceValue {
    pub index: Option<u32>,
    pub r#type: TypeValue,
}