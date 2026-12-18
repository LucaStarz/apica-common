use crate::operations::common::equals_value;
use crate::results::{Element, OperationResult, Signal};
use crate::values::Value;

const OPERATOR_NAME: &str = "!=";

pub fn not_equals(left: &Element, right: &Element) -> OperationResult {
    match equals_value(&left.value, &right.value) {
        Some(result) => Ok(Element::init(Value::Boolean(Some(!result)))),
        None => Err(Signal::binary_operation_error(OPERATOR_NAME, left, right)),
    }
}