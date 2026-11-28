use crate::results::{Element, OperationResult, Signal};
use crate::values::{ListValue, Value};

const OPERATOR_NAME: &str = "*";

enum RepeatCount {
    Ok(usize),
    Negative,
    Unsupported,
}

#[inline]
fn extract_repeat_count(right: &Value) -> RepeatCount {
    match right {
        Value::Integer(Some(n)) => {
            if *n < 0 {
                RepeatCount::Negative
            } else {
                RepeatCount::Ok(*n as usize)
            }
        }
        Value::UnsignedInteger(Some(n)) => RepeatCount::Ok(*n as usize),
        Value::Boolean(Some(b)) => RepeatCount::Ok(usize::from(*b)),
        Value::Character(Some(c)) => RepeatCount::Ok(*c as usize),
        _ => RepeatCount::Unsupported,
    }
}

pub fn multiply(left: &Element, right: &Element) -> OperationResult {
    if left.value.is_null() || right.value.is_null() {
        return Err(Signal::null_operation_error(OPERATOR_NAME));
    }

    let result = match (&left.value, &right.value) {
        (Value::Integer(Some(left_value)), Value::Integer(Some(right_value))) => {
            Some(Value::Integer(Some(left_value.wrapping_mul(*right_value))))
        }
        (Value::Integer(Some(left_value)), Value::UnsignedInteger(Some(right_value))) => {
            Some(Value::Integer(Some(left_value.wrapping_mul(*right_value as i64))))
        }
        (Value::Integer(Some(left_value)), Value::Float(Some(right_value))) => {
            Some(Value::Float(Some(*left_value as f64 * *right_value)))
        }
        (Value::Integer(Some(left_value)), Value::Boolean(Some(right_value))) => {
            Some(Value::Integer(Some(left_value.wrapping_mul(i64::from(*right_value)))))
        }
        (Value::Integer(Some(left_value)), Value::Character(Some(right_value))) => {
            Some(Value::Integer(Some(left_value.wrapping_mul(i64::from(*right_value)))))
        }

        (Value::UnsignedInteger(Some(left_value)), Value::Integer(Some(right_value))) => {
            Some(Value::Integer(Some((*left_value as i64).wrapping_mul(*right_value))))
        }
        (Value::UnsignedInteger(Some(left_value)), Value::UnsignedInteger(Some(right_value))) => {
            Some(Value::UnsignedInteger(Some(left_value.wrapping_mul(*right_value))))
        }
        (Value::UnsignedInteger(Some(left_value)), Value::Float(Some(right_value))) => {
            Some(Value::Float(Some(*left_value as f64 * *right_value)))
        }
        (Value::UnsignedInteger(Some(left_value)), Value::Boolean(Some(right_value))) => {
            Some(Value::UnsignedInteger(Some(left_value.wrapping_mul(u64::from(*right_value)))))
        }
        (Value::UnsignedInteger(Some(left_value)), Value::Character(Some(right_value))) => {
            Some(Value::UnsignedInteger(Some(left_value.wrapping_mul(u64::from(*right_value)))))
        }

        (Value::Float(Some(left_value)), Value::Integer(Some(right_value))) => {
            Some(Value::Float(Some(*left_value * *right_value as f64)))
        }
        (Value::Float(Some(left_value)), Value::UnsignedInteger(Some(right_value))) => {
            Some(Value::Float(Some(*left_value * *right_value as f64)))
        }
        (Value::Float(Some(left_value)), Value::Float(Some(right_value))) => {
            Some(Value::Float(Some(*left_value * *right_value)))
        }
        (Value::Float(Some(left_value)), Value::Boolean(Some(right_value))) => {
            Some(Value::Float(Some(*left_value * f64::from(u8::from(*right_value)))))
        }
        (Value::Float(Some(left_value)), Value::Character(Some(right_value))) => {
            Some(Value::Float(Some(*left_value * f64::from(*right_value))))
        }

        (Value::Boolean(Some(left_value)), Value::Integer(Some(right_value))) => {
            Some(Value::Integer(Some(i64::from(*left_value).wrapping_mul(*right_value))))
        }
        (Value::Boolean(Some(left_value)), Value::UnsignedInteger(Some(right_value))) => {
            Some(Value::UnsignedInteger(Some(u64::from(*left_value).wrapping_mul(*right_value))))
        }
        (Value::Boolean(Some(left_value)), Value::Float(Some(right_value))) => {
            Some(Value::Float(Some(f64::from(u8::from(*left_value)) * *right_value)))
        }
        (Value::Boolean(Some(left_value)), Value::Boolean(Some(right_value))) => {
            Some(Value::UnsignedInteger(Some(u64::from(*left_value) * u64::from(*right_value))))
        }
        (Value::Boolean(Some(left_value)), Value::Character(Some(right_value))) => {
            Some(Value::Character(Some(u32::from(*left_value).wrapping_mul(*right_value))))
        }

        (Value::Character(Some(left_value)), Value::Integer(Some(right_value))) => {
            Some(Value::Integer(Some(i64::from(*left_value).wrapping_mul(*right_value))))
        }
        (Value::Character(Some(left_value)), Value::UnsignedInteger(Some(right_value))) => {
            Some(Value::UnsignedInteger(Some(u64::from(*left_value).wrapping_mul(*right_value))))
        }
        (Value::Character(Some(left_value)), Value::Float(Some(right_value))) => {
            Some(Value::Float(Some(f64::from(*left_value) * *right_value)))
        }
        (Value::Character(Some(left_value)), Value::Boolean(Some(right_value))) => {
            Some(Value::Character(Some(left_value.wrapping_mul(u32::from(*right_value)))))
        }
        (Value::Character(Some(left_value)), Value::Character(Some(right_value))) => {
            Some(Value::Character(Some(left_value.wrapping_mul(*right_value))))
        }

        (Value::String(Some(left_value)), right_value) => {
            let count = match extract_repeat_count(right_value) {
                RepeatCount::Ok(n) => n,
                RepeatCount::Negative => return Err(Signal::negative_right_operand_error()),
                RepeatCount::Unsupported => {
                    return Err(Signal::binary_operation_error(OPERATOR_NAME, left, right))
                }
            };
            Some(Value::string(left_value.repeat(count)))
        }

        (Value::List(left_list), right_value) => {
            let count = match extract_repeat_count(right_value) {
                RepeatCount::Ok(n) => n,
                RepeatCount::Negative => return Err(Signal::negative_right_operand_error()),
                RepeatCount::Unsupported => {
                    return Err(Signal::binary_operation_error(OPERATOR_NAME, left, right))
                }
            };

            let src_items = left_list.items.as_ref().unwrap();
            let mut repeated = Vec::with_capacity(src_items.len().saturating_mul(count));
            for _ in 0..count {
                repeated.extend_from_slice(src_items);
            }

            Some(Value::List(Box::new(ListValue {
                items: Some(repeated),
                r#type: left_list.r#type.clone(),
            })))
        }

        _ => None,
    };

    match result {
        Some(v) => Ok(Element::init(v)),
        None => Err(Signal::binary_operation_error(OPERATOR_NAME, left, right)),
    }
}