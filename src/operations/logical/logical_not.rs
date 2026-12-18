use crate::results::{Element, OperationResult, Signal};
use crate::values::Value;

const OPERATOR_NAME: &str = "!";

pub fn logical_not(operand: &Element) -> OperationResult {
    let result = match &operand.value {
        Value::Null => Some(true),
        Value::Integer(value) => Some(value.unwrap_or(0) == 0),
        Value::UnsignedInteger(value) => Some(value.unwrap_or(0) == 0),
        Value::Float(value) => Some(value.unwrap_or(0.0) == 0.0),
        Value::Boolean(value) => Some(!value.unwrap_or(false)),
        Value::Character(value) => Some(value.unwrap_or(0) == 0),
        Value::String(value) => Some(value.as_deref().is_none_or(str::is_empty)),
        Value::Error(value) => Some(value.name.is_none()),
        Value::Type(_) => None,
        Value::Reference(value) => Some(value.index.is_none()),
        Value::List(value) => Some(value.items.as_ref().is_none_or(|items| items.is_empty())),
        Value::Dict(value) => Some(value.entries.as_ref().is_none_or(|entries| entries.is_empty())),
        Value::Function(value) => Some(value.address.is_none()),
        Value::Struct(value) => Some(value.fields.is_none()),
        Value::Set(value) => Some(value.items.as_ref().is_none_or(|items| items.is_empty())),
    };

    match result {
        Some(b) => Ok(Element::init(Value::Boolean(Some(b)))),
        None => Err(Signal::unary_operation_error(OPERATOR_NAME, operand)),
    }
}