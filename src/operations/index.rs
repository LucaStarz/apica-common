use crate::operations::{assign, convert, repr, repr_type};
use crate::results::{Element, ElementModifier, Signal};
use crate::values::{ReferenceStep, TypeValue, Value};
use crate::values::dict_value::DictKey;
use crate::constants::errors;

fn resolve_raw_index(index: &Element, op_name: &'static str) -> Result<i128, Signal> {
    match index.value {
        Value::Integer(Some(i)) => Ok(i128::from(i)),
        Value::UnsignedInteger(Some(u)) => Ok(i128::from(u)),
        Value::Integer(None) | Value::UnsignedInteger(None) | Value::Null => {
            Err(Signal::null_operation_error(op_name))
        }
        _ => Err(Signal::error(errors::INDEX_ERROR, "Index must be an <int> or a <uint>")),
    }
}

/// Position of `index` in a list of `length` elements; a negative one counts from the end.
fn resolve_position(index: i128, length: usize) -> Result<usize, Signal> {
    let resolved = if index < 0 { length as i128 + index } else { index };
    usize::try_from(resolved).ok().filter(|&position| position < length).ok_or_else(|| {
        Signal::error(
            errors::INDEX_OUT_OF_BOUNDS_ERROR,
            format!("List index {index} out of bounds for length {length}"),
        )
    })
}

/// Key `idx` converted to `key_type`, the type of the keys of a dict.
fn resolve_key(key_type: &TypeValue, idx: &Element) -> Result<DictKey, Signal> {
    let raw_key = DictKey::from_value(&idx.value)?;
    let converted_key = convert(&Element::init(raw_key.to_value()), key_type, true).map_err(|_| {
        Signal::error(
            errors::TYPE_ERROR,
            format!("Invalid key type for dictionary expecting {}", repr_type(key_type)),
        )
    })?;
    DictKey::from_value(&converted_key.value)
}

fn missing_key_error(idx: &Element) -> Signal {
    Signal::error(errors::KEY_ERROR, format!("Key `{}` not found in dictionary", repr(idx)))
}

const OPERATOR_ACCESS_NAME: &str = "[]";
const OPERATOR_ASSIGN_NAME: &str = "[]=";

pub fn index(target: &Element, idx: &Element) -> Result<Element, Signal> {
    match &target.value {
        Value::List(list_val) => {
            let raw_idx = resolve_raw_index(idx, OPERATOR_ACCESS_NAME)?;
            let Some(items) = &list_val.items else {
                return Err(Signal::null_operation_error(OPERATOR_ACCESS_NAME));
            };
            let position = resolve_position(raw_idx, items.len())?;
            Ok(Element::init(items[position].clone()))
        }
        Value::Dict(dict_val) => {
            let Some(entries) = &dict_val.entries else {
                return Err(Signal::null_operation_error(OPERATOR_ACCESS_NAME));
            };
            let key = resolve_key(&dict_val.key_type, idx)?;

            match entries.get(&key) {
                Some(val) => Ok(Element::init(val.clone())),
                None => Err(missing_key_error(idx)),
            }
        }
        Value::String(Some(s)) => {
            let raw_idx = resolve_raw_index(idx, OPERATOR_ACCESS_NAME)?;
            let chars: Vec<char> = s.chars().collect();
            let len = chars.len() as i128;
            let resolved = if raw_idx < 0 { len + raw_idx } else { raw_idx };
            if resolved < 0 || resolved >= len {
                return Err(Signal::error(
                    errors::INDEX_OUT_OF_BOUNDS_ERROR,
                    format!("String index {raw_idx} out of bounds for length {len}"),
                ));
            }
            Ok(Element::init(Value::Character(Some(
                chars[resolved as usize] as u32,
            ))))
        }
        Value::String(None) | Value::Null => Err(Signal::null_operation_error(OPERATOR_ACCESS_NAME)),
        _ => Err(Signal::error(
            errors::INDEX_ERROR,
            "Indexing `[]` is only supported on lists, dictionaries, and strings",
        )),
    }
}

/// The element `idx` of a list or a dict, where it is.
pub fn element<'a>(target: &'a Value, idx: &Element) -> Result<&'a Value, Signal> {
    match target {
        Value::List(list_val) => {
            let raw_idx = resolve_raw_index(idx, OPERATOR_ACCESS_NAME)?;
            let Some(items) = &list_val.items else {
                return Err(Signal::null_operation_error(OPERATOR_ACCESS_NAME));
            };
            Ok(&items[resolve_position(raw_idx, items.len())?])
        }
        Value::Dict(dict_val) => {
            let Some(entries) = &dict_val.entries else {
                return Err(Signal::null_operation_error(OPERATOR_ACCESS_NAME));
            };
            entries.get(&resolve_key(&dict_val.key_type, idx)?).ok_or_else(|| missing_key_error(idx))
        }
        value if value.is_null() => Err(Signal::null_operation_error(OPERATOR_ACCESS_NAME)),
        _ => Err(Signal::error(errors::INDEX_ERROR, "Only a list or a dictionary has elements")),
    }
}

/// `element`, to modify it.
pub fn element_mut<'a>(target: &'a mut Value, idx: &Element) -> Result<&'a mut Value, Signal> {
    match target {
        Value::List(list_val) => {
            let raw_idx = resolve_raw_index(idx, OPERATOR_ACCESS_NAME)?;
            let Some(items) = &mut list_val.items else {
                return Err(Signal::null_operation_error(OPERATOR_ACCESS_NAME));
            };
            let position = resolve_position(raw_idx, items.len())?;
            Ok(&mut items[position])
        }
        Value::Dict(dict_val) => {
            let Some(entries) = &mut dict_val.entries else {
                return Err(Signal::null_operation_error(OPERATOR_ACCESS_NAME));
            };
            entries.get_mut(&resolve_key(&dict_val.key_type, idx)?).ok_or_else(|| missing_key_error(idx))
        }
        value if value.is_null() => Err(Signal::null_operation_error(OPERATOR_ACCESS_NAME)),
        _ => Err(Signal::error(errors::INDEX_ERROR, "Only a list or a dictionary has elements")),
    }
}

/// The step from the collection `target` to its element `idx`, which must exist: what a
/// reference to `target[idx]` follows.
pub fn element_step(target: &Value, idx: &Element) -> Result<ReferenceStep, Signal> {
    match target {
        Value::List(list_val) => {
            let raw_idx = resolve_raw_index(idx, OPERATOR_ACCESS_NAME)?;
            let Some(items) = &list_val.items else {
                return Err(Signal::null_operation_error(OPERATOR_ACCESS_NAME));
            };
            Ok(ReferenceStep::Item(resolve_position(raw_idx, items.len())?))
        }
        Value::Dict(dict_val) => {
            let Some(entries) = &dict_val.entries else {
                return Err(Signal::null_operation_error(OPERATOR_ACCESS_NAME));
            };
            let key = resolve_key(&dict_val.key_type, idx)?;
            if entries.contains_key(&key) {
                Ok(ReferenceStep::Key(key))
            } else {
                Err(missing_key_error(idx))
            }
        }
        value if value.is_null() => Err(Signal::null_operation_error(OPERATOR_ACCESS_NAME)),
        _ => Err(Signal::error(
            errors::TYPE_ERROR,
            "Only an element of a list or a value of a dict can be referenced",
        )),
    }
}

/// `element = rhs`, the element keeping its type. It is left as it is when the value does not fit.
fn replace_element(element: &mut Value, rhs: &Element, not_nullable: bool) -> Result<(), Signal> {
    if matches!(element, Value::Null) {
        *element = rhs.value.clone();
        return Ok(());
    }
    let mut slot = Element {
        value: std::mem::replace(element, Value::Null),
        modifier: ElementModifier { not_nullable, constant: false },
    };
    let result = assign(&mut slot, rhs);
    *element = slot.value;
    result.map(|_| ())
}

pub fn index_assign(target: &mut Element, idx: &Element, rhs: &Element) -> Result<(), Signal> {
    if target.modifier.constant {
        return Err(Signal::error(
            errors::CONSTANT_ASSIGN_ERROR,
            "Cannot assign to an index of a constant collection",
        ));
    }

    match &mut target.value {
        Value::List(list_val) => {
            let raw_idx = resolve_raw_index(idx, OPERATOR_ASSIGN_NAME)?;
            let Some(items) = &mut list_val.items else {
                return Err(Signal::null_operation_error(OPERATOR_ASSIGN_NAME));
            };
            let target_idx = resolve_position(raw_idx, items.len())?;
            if !list_val.r#type.is_nullable && rhs.value.is_null() {
                return Err(Signal::null_operation_error(OPERATOR_ASSIGN_NAME));
            }
            replace_element(&mut items[target_idx], rhs, !list_val.r#type.is_nullable)
        }
        Value::Dict(dict_val) => {
            let Some(entries) = &mut dict_val.entries else {
                return Err(Signal::null_operation_error(OPERATOR_ASSIGN_NAME));
            };

            if !dict_val.value_type.is_nullable && rhs.value.is_null() {
                return Err(Signal::null_operation_error(OPERATOR_ASSIGN_NAME));
            }

            let key = resolve_key(&dict_val.key_type, idx)?;

            if let Some(existing) = entries.get_mut(&key) {
                if matches!(existing, Value::Null) {
                    *existing = convert(rhs, &dict_val.value_type, true)?.value;
                } else {
                    replace_element(existing, rhs, !dict_val.value_type.is_nullable)?;
                }
            } else {
                let converted_val = convert(rhs, &dict_val.value_type, true).map_err(|_| {
                    Signal::error(
                        errors::TYPE_ERROR,
                        format!(
                            "Incompatible value type in dictionary assignment expecting {}",
                            repr_type(&dict_val.value_type)
                        ),
                    )
                })?;
                entries.insert(key, converted_val.value);
            }

            Ok(())
        }
        Value::String(_) => Err(Signal::error(
            errors::TYPE_ERROR,
            "Strings are immutable and do not support index assignment",
        )),
        Value::Null => Err(Signal::null_operation_error(OPERATOR_ASSIGN_NAME)),
        _ => Err(Signal::error(
            errors::INDEX_ERROR,
            "Index assignment `[]=` is only supported on lists and dictionaries",
        )),
    }
}