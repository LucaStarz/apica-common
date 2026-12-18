//! The methods of the sets.

use std::collections::HashSet;
use crate::bytecodes::BuiltinMethodBytecode;
use crate::constants::errors;
use crate::operations::convert;
use crate::results::{Element, Signal};
use crate::values::{SetValue, TypeValue, Value};
use crate::values::dict_value::DictKey;
use super::wrong_receiver;

/// The elements of a `set` or `list` argument of a set method, as elements of `r#type`.
fn set_argument(arg: &Element, r#type: &TypeValue, method: BuiltinMethodBytecode) -> Result<HashSet<DictKey>, Signal> {
    let values: Vec<Value> = match &arg.value {
        Value::Set(other) => other.sorted_values().ok_or_else(Signal::not_nullable_operation_error)?,
        Value::List(other) => other.items.clone().ok_or_else(Signal::not_nullable_operation_error)?,
        Value::Null => return Err(Signal::not_nullable_operation_error()),
        _ => {
            return Err(Signal::error(
                errors::TYPE_ERROR,
                format!("Method `{}` takes a set or a list", method.source_name()),
            ));
        }
    };
    values.iter().map(|value| set_element(&Element::init(value.clone()), r#type, method.source_name())).collect()
}

/// `value` as an element of a set of `r#type`.
pub fn set_element(value: &Element, r#type: &TypeValue, name: &str) -> Result<DictKey, Signal> {
    let converted = convert(value, r#type, true).map_err(|_| {
        Signal::error(
            errors::TYPE_ERROR,
            format!("Method `{name}` expects elements of type {}", crate::operations::repr_type(r#type)),
        )
    })?;
    DictKey::from_value(&converted.value)
}

/// `union`, `intersect`, `except` and `isSubsetOf` on a set.
pub(super) fn set_operation(receiver: &Element, method: BuiltinMethodBytecode, arg: &Element) -> Result<Value, Signal> {
    use BuiltinMethodBytecode as M;
    let Value::Set(set) = &receiver.value else {
        return Err(wrong_receiver(receiver, method));
    };
    let items = set.items.as_ref().ok_or_else(|| Signal::null_method_error(method.source_name()))?;
    let other = set_argument(arg, &set.r#type, method)?;
    let items: HashSet<DictKey> = match method {
        M::Union => items.union(&other).cloned().collect(),
        M::Intersect => items.intersection(&other).cloned().collect(),
        M::Except => items.difference(&other).cloned().collect(),
        _ => return Ok(Value::Boolean(Some(items.is_subset(&other)))),
    };
    Ok(Value::Set(Box::new(SetValue::new(Some(items), set.r#type.clone()))))
}
