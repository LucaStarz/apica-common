use crate::operations::common::{extract_shift_amount, ShiftExtract};
use crate::results::{Element, OperationResult, Signal};
use crate::values::Value;

const OPERATOR_NAME: &str = ">>";

pub fn right_shift(left: &Element, right: &Element) -> OperationResult {
    if left.value.is_null() || right.value.is_null() {
        return Err(Signal::null_operation_error(OPERATOR_NAME));
    }

    let shift = match extract_shift_amount(&right.value) {
        ShiftExtract::Ok(s) => s,
        ShiftExtract::Negative => return Err(Signal::negative_right_operand_error()),
        ShiftExtract::Unsupported => return Err(Signal::binary_operation_error(OPERATOR_NAME, left, right)),
    };

    let result = match &left.value {
        Value::Integer(Some(l)) => {
            if shift >= 64 {
                Some(Value::Integer(Some(if *l < 0 { -1 } else { 0 })))
            } else {
                Some(Value::Integer(Some(*l >> (shift as u32))))
            }
        }
        Value::UnsignedInteger(Some(l)) => {
            if shift >= 64 {
                Some(Value::UnsignedInteger(Some(0)))
            } else {
                Some(Value::UnsignedInteger(Some(*l >> (shift as u32))))
            }
        }
        Value::Boolean(Some(l)) => {
            if shift >= 64 {
                Some(Value::UnsignedInteger(Some(0)))
            } else {
                Some(Value::UnsignedInteger(Some(u64::from(*l) >> (shift as u32))))
            }
        }
        Value::Character(Some(l)) => {
            if shift >= 32 {
                Some(Value::Character(Some(0)))
            } else {
                Some(Value::Character(Some(*l >> (shift as u32))))
            }
        }
        _ => None,
    };

    match result {
        Some(value) => Ok(Element::init(value)),
        None => Err(Signal::binary_operation_error(OPERATOR_NAME, left, right)),
    }
}