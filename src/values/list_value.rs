use crate::values::{TypeValue, Value};

#[derive(Debug, Clone, PartialEq)]
pub struct ListValue {
    pub items: Option<Vec<Value>>,
    pub r#type: TypeValue,
}