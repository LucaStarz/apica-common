use crate::results::{Element, OperationResult, Signal};
use crate::values::Value;

const OPERATOR_NAME: &str = "~";

pub fn bitwise_not(operand: &Element) -> OperationResult {
    if operand.value.is_null() {
        return Err(Signal::null_operation_error(OPERATOR_NAME));
    }

    let result = match &operand.value {
        Value::Integer(Some(value)) => Some(Value::Integer(Some(!*value))),
        Value::UnsignedInteger(Some(value)) => Some(Value::UnsignedInteger(Some(!*value))),
        Value::Boolean(Some(value)) => Some(Value::Boolean(Some(!*value))),
        Value::Character(Some(value)) => Some(Value::Character(Some(!*value))),
        _ => None,
    };

    match result {
        Some(value) => Ok(Element::init(value)),
        None => Err(Signal::unary_operation_error(OPERATOR_NAME, operand)),
    }
}