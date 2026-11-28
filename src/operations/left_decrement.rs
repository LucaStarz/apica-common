use crate::results::{Element, OperationResult, Signal};
use crate::values::Value;

const OPERATOR_NAME: &str = "left --";

pub fn left_decrement(operand: &mut Element) -> OperationResult {
    if operand.value.is_null() {
        return Err(Signal::null_operation_error(OPERATOR_NAME));
    }
    if operand.modifier.constant {
        return Err(Signal::constant_operation_error(OPERATOR_NAME));
    }

    let result = match &mut operand.value {
        Value::Integer(Some(value)) => {
            *value = value.wrapping_sub(1);
            Some(Value::Integer(Some(*value)))
        }
        Value::UnsignedInteger(Some(value)) => {
            *value = value.wrapping_sub(1);
            Some(Value::UnsignedInteger(Some(*value)))
        }
        Value::Float(Some(value)) => {
            *value -= 1.0;
            Some(Value::Float(Some(*value)))
        }
        Value::Character(Some(value)) => {
            *value = value.wrapping_sub(1);
            Some(Value::Character(Some(*value)))
        }
        _ => None,
    };

    match result {
        Some(value) => Ok(Element::init(value)),
        None => Err(Signal::unary_operation_error(OPERATOR_NAME, operand)),
    }
}