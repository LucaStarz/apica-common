use crate::results::Element;
use crate::utils::boolean_state;
use crate::values::Value;

#[inline]
pub fn logical_and(left: &Element, right: &Element) -> Element {
    let result = boolean_state(&left.value) && boolean_state(&right.value);
    Element::init(Value::Boolean(Some(result)))
}