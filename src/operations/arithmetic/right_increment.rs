use crate::results::{Element, OperationResult, Signal};
use crate::values::Value;

const OPERATOR_NAME: &str = "right ++";

pub fn right_increment(operand: &mut Element) -> OperationResult {
    if operand.value.is_null() {
        return Err(Signal::null_operation_error(OPERATOR_NAME));
    }
    if operand.modifier.constant {
        return Err(Signal::constant_operation_error(OPERATOR_NAME));
    }

    let result = match &mut operand.value {
        Value::Integer(Some(value)) => {
            let old = *value;
            *value = value.wrapping_add(1);
            Some(Value::Integer(Some(old)))
        }
        Value::UnsignedInteger(Some(value)) => {
            let old = *value;
            *value = value.wrapping_add(1);
            Some(Value::UnsignedInteger(Some(old)))
        }
        Value::Float(Some(value)) => {
            let old = *value;
            *value += 1.0;
            Some(Value::Float(Some(old)))
        }
        Value::Character(Some(value)) => {
            let old = *value;
            *value = value.wrapping_add(1);
            Some(Value::Character(Some(old)))
        }
        _ => None,
    };

    match result {
        Some(value) => Ok(Element::init(value)),
        None => Err(Signal::unary_operation_error(OPERATOR_NAME, operand)),
    }
}