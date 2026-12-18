use crate::operations::common::compare_ordered;
use crate::results::{Element, OperationResult, Signal};
use crate::values::Value;

const OPERATOR_NAME: &str = ">=";

pub fn greater_or_equals(left: &Element, right: &Element) -> OperationResult {
    if left.value.is_null() || right.value.is_null() {
        return Err(Signal::null_operation_error(OPERATOR_NAME));
    }
    
    match compare_ordered(&left.value, &right.value) {
        Some(ord) => Ok(Element::init(Value::Boolean(Some(ord.is_ge())))),
        None => Err(Signal::binary_operation_error(OPERATOR_NAME, left, right)),
    }
}