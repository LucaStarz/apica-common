use crate::results::{Element, OperationResult, Signal};
use crate::values::Value;

const OPERATOR_NAME: &str = "^";

pub fn bitwise_xor(left: &Element, right: &Element) -> OperationResult {
    if left.value.is_null() || right.value.is_null() {
        return Err(Signal::null_operation_error(OPERATOR_NAME));
    }

    let result = match (&left.value, &right.value) {
        (Value::Integer(Some(left_value)), Value::Integer(Some(right_value))) => Some(Value::Integer(Some(*left_value ^ *right_value))),
        (Value::Integer(Some(left_value)), Value::UnsignedInteger(Some(right_value))) => {
            Some(Value::Integer(Some(*left_value ^ (*right_value as i64))))
        }
        (Value::Integer(Some(left_value)), Value::Float(Some(right_value))) => {
            Some(Value::Integer(Some(*left_value ^ (*right_value as i64))))
        }
        (Value::Integer(Some(left_value)), Value::Boolean(Some(right_value))) => {
            Some(Value::Integer(Some(*left_value ^ i64::from(*right_value))))
        }
        (Value::Integer(Some(left_value)), Value::Character(Some(right_value))) => {
            Some(Value::Integer(Some(*left_value ^ i64::from(*right_value))))
        }

        (Value::UnsignedInteger(Some(left_value)), Value::Integer(Some(right_value))) => {
            Some(Value::Integer(Some((*left_value as i64) ^ *right_value)))
        }
        (Value::UnsignedInteger(Some(left_value)), Value::UnsignedInteger(Some(right_value))) => {
            Some(Value::UnsignedInteger(Some(*left_value ^ *right_value)))
        }
        (Value::UnsignedInteger(Some(left_value)), Value::Float(Some(right_value))) => {
            Some(Value::Integer(Some((*left_value as i64) ^ (*right_value as i64))))
        }
        (Value::UnsignedInteger(Some(left_value)), Value::Boolean(Some(right_value))) => {
            Some(Value::UnsignedInteger(Some(*left_value ^ u64::from(*right_value))))
        }
        (Value::UnsignedInteger(Some(left_value)), Value::Character(Some(right_value))) => {
            Some(Value::UnsignedInteger(Some(*left_value ^ u64::from(*right_value))))
        }

        (Value::Float(Some(left_value)), Value::Integer(Some(right_value))) => {
            Some(Value::Integer(Some((*left_value as i64) ^ *right_value)))
        }
        (Value::Float(Some(left_value)), Value::UnsignedInteger(Some(right_value))) => {
            Some(Value::Integer(Some((*left_value as i64) ^ (*right_value as i64))))
        }
        (Value::Float(Some(left_value)), Value::Float(Some(right_value))) => {
            Some(Value::Integer(Some((*left_value as i64) ^ (*right_value as i64))))
        }
        (Value::Float(Some(left_value)), Value::Boolean(Some(right_value))) => {
            Some(Value::Integer(Some((*left_value as i64) ^ i64::from(*right_value))))
        }
        (Value::Float(Some(left_value)), Value::Character(Some(right_value))) => {
            Some(Value::Integer(Some((*left_value as i64) ^ i64::from(*right_value))))
        }

        (Value::Boolean(Some(left_value)), Value::Integer(Some(right_value))) => {
            Some(Value::Integer(Some(i64::from(*left_value) ^ *right_value)))
        }
        (Value::Boolean(Some(left_value)), Value::UnsignedInteger(Some(right_value))) => {
            Some(Value::UnsignedInteger(Some(u64::from(*left_value) ^ *right_value)))
        }
        (Value::Boolean(Some(left_value)), Value::Float(Some(right_value))) => {
            Some(Value::Integer(Some(i64::from(*left_value) ^ (*right_value as i64))))
        }
        (Value::Boolean(Some(left_value)), Value::Boolean(Some(right_value))) => Some(Value::Boolean(Some(*left_value != *right_value))),
        (Value::Boolean(Some(left_value)), Value::Character(Some(right_value))) => {
            Some(Value::Character(Some(u32::from(*left_value) ^ *right_value)))
        }

        (Value::Character(Some(left_value)), Value::Integer(Some(right_value))) => {
            Some(Value::Integer(Some(i64::from(*left_value) ^ *right_value)))
        }
        (Value::Character(Some(left_value)), Value::UnsignedInteger(Some(right_value))) => {
            Some(Value::UnsignedInteger(Some(u64::from(*left_value) ^ *right_value)))
        }
        (Value::Character(Some(left_value)), Value::Float(Some(right_value))) => {
            Some(Value::Integer(Some(i64::from(*left_value) ^ (*right_value as i64))))
        }
        (Value::Character(Some(left_value)), Value::Boolean(Some(right_value))) => {
            Some(Value::Character(Some(*left_value ^ u32::from(*right_value))))
        }
        (Value::Character(Some(left_value)), Value::Character(Some(right_value))) => {
            Some(Value::Character(Some(*left_value ^ *right_value)))
        }

        _ => None,
    };

    match result {
        Some(value) => Ok(Element::init(value)),
        None => Err(Signal::binary_operation_error(OPERATOR_NAME, left, right)),
    }
}