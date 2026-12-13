use std::collections::HashMap;
use crate::results::Signal;
use crate::values::{TypeValue, Value};
use crate::constants::errors;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DictKey {
    Integer(i64),
    UnsignedInteger(u64),
    Boolean(bool),
    Character(u32),
    String(crate::values::Text),
}

impl DictKey {
    pub fn from_value(value: &Value) -> Result<Self, Signal> {
        match value {
            Value::Integer(Some(i)) => Ok(Self::Integer(*i)),
            Value::UnsignedInteger(Some(u)) => Ok(Self::UnsignedInteger(*u)),
            Value::Boolean(Some(b)) => Ok(Self::Boolean(*b)),
            Value::Character(Some(c)) => Ok(Self::Character(*c)),
            Value::String(Some(s)) => Ok(Self::String(s.clone())),

            Value::Null | Value::Integer(None) | Value::UnsignedInteger(None)
            | Value::Boolean(None) | Value::Character(None) | Value::String(None) => Err(Signal::null_operation_error("hash")),

            _ => Err(Signal::error(
                errors::TYPE_ERROR,
                "Dictionary keys must be scalar values (int, uint, bool, char or string)"
            )),
        }
    }

    pub fn to_value(&self) -> Value {
        match self {
            Self::Integer(i) => Value::Integer(Some(*i)),
            Self::UnsignedInteger(u) => Value::UnsignedInteger(Some(*u)),
            Self::Boolean(b) => Value::Boolean(Some(*b)),
            Self::Character(c) => Value::Character(Some(*c)),
            Self::String(s) => Value::String(Some(s.clone())),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DictValue {
    pub key_type: TypeValue,
    pub value_type: TypeValue,
    pub entries: Option<HashMap<DictKey, Value>>,
}