//! Conversions of the lists, sets, dicts and structures.

use std::collections::{HashMap, HashSet};
use crate::bytecodes::TypeBytecode;
use crate::operations::repr::{repr_dict, repr_list, repr_set, repr_struct};
use crate::results::Element;
use crate::values::{ListValue, SetValue, StructValue, TypeValue, Value};
use crate::values::dict_value::{DictKey, DictValue};
use super::convert;

/// Whether values of type `from` hold numbers of another kind than `target` asks for: a
/// collection of them is accepted as it is, but a cast converts its elements.
fn changes_numbers(target: &TypeValue, from: &TypeValue) -> bool {
    let is_number = |kind| {
        matches!(kind, TypeBytecode::Int | TypeBytecode::UnsignedInt | TypeBytecode::Float)
    };
    match target.kind {
        TypeBytecode::List | TypeBytecode::Dict | TypeBytecode::Set => {
            target.contained.iter().zip(&from.contained).any(|(t, f)| changes_numbers(t, f))
        }
        kind => is_number(kind) && is_number(from.kind) && kind != from.kind,
    }
}

pub(super) fn convert_list(left: &ListValue, target: &TypeValue, auto: bool) -> Option<Element> {
    let value = match target.kind {
        TypeBytecode::Any => Value::List(Box::new(left.clone())),
        TypeBytecode::List => {
            let target_inner = target.contained.first()?;

            let Some(src_items) = left.items.as_ref() else {
                if !target.is_nullable {
                    return None;
                }
                return Some(Element::init(Value::List(Box::new(ListValue {
                    items: None,
                    r#type: target_inner.clone(),
                }))));
            };

            if target_inner.can_collect(&left.r#type) && !changes_numbers(target_inner, &left.r#type) {
                return Some(Element::init(Value::List(Box::new(left.clone()))));
            }

            let mut new_items = Vec::with_capacity(src_items.len());
            for item in src_items {
                let item_elem = Element::init(item.clone());
                match convert(&item_elem, target_inner, auto) {
                    Ok(converted) => new_items.push(converted.value),
                    Err(_) => return None,
                }
            }

            Value::List(Box::new(ListValue {
                items: Some(new_items),
                r#type: target_inner.clone(),
            }))
        }
        // Only asked: the repeated elements are dropped.
        TypeBytecode::Set if !auto => {
            let element = target.contained.first()?;
            let items = match left.items.as_ref() {
                Some(items) => Some(set_items(items.iter(), element)?),
                None if target.is_nullable => None,
                None => return None,
            };
            Value::Set(Box::new(SetValue::new(items, element.clone())))
        }
        TypeBytecode::Bool => {
            if auto {
                return None;
            }
            Value::Boolean(Some(
                left.items.as_ref().is_some_and(|items| !items.is_empty()),
            ))
        }
        TypeBytecode::String => {
            if auto {
                return None;
            }
            Value::String(repr_list(left).map(Into::into))
        }
        TypeBytecode::Type => {
            if auto {
                return None;
            }
            Value::Type(Box::new(TypeValue::with_contained(
                TypeBytecode::List,
                target.is_nullable,
                vec![left.r#type.clone()],
            )))
        }
        _ => return None,
    };
    Some(Element::init(value))
}

/// The elements `items` converted to `element`, a type of dictionary keys.
fn set_items<'a>(items: impl Iterator<Item = &'a Value>, element: &TypeValue) -> Option<HashSet<DictKey>> {
    items
        .map(|item| {
            let converted = convert(&Element::init(item.clone()), element, false).ok()?;
            DictKey::from_value(&converted.value).ok()
        })
        .collect()
}

pub(super) fn convert_set(left: &SetValue, target: &TypeValue, auto: bool) -> Option<Element> {
    let value = match target.kind {
        TypeBytecode::Any => Value::Set(Box::new(left.clone())),
        TypeBytecode::Set => {
            let element = target.contained.first()?;
            match left.items.as_ref() {
                None if !target.is_nullable => return None,
                None => Value::Set(Box::new(SetValue::new(None, element.clone()))),
                Some(_) if element.can_collect(&left.r#type) && !changes_numbers(element, &left.r#type) => {
                    Value::Set(Box::new(left.clone()))
                }
                Some(_) => {
                    let values = left.sorted_values()?;
                    Value::Set(Box::new(SetValue::new(Some(set_items(values.iter(), element)?), element.clone())))
                }
            }
        }
        // The elements in the order of the keys of a dictionary.
        TypeBytecode::List if !auto => {
            let element = target.contained.first()?;
            let Some(values) = left.sorted_values() else {
                return target.is_nullable.then(|| Element::init(Value::List(Box::new(ListValue { items: None, r#type: element.clone() }))));
            };
            let items = values
                .into_iter()
                .map(|item| convert(&Element::init(item), element, false).ok().map(|e| e.value))
                .collect::<Option<Vec<_>>>()?;
            Value::List(Box::new(ListValue { items: Some(items), r#type: element.clone() }))
        }
        TypeBytecode::Bool if !auto => Value::Boolean(Some(left.items.as_ref().is_some_and(|items| !items.is_empty()))),
        TypeBytecode::String if !auto => Value::String(repr_set(left).map(Into::into)),
        TypeBytecode::Type if !auto => Value::Type(Box::new(TypeValue::with_contained(
            TypeBytecode::Set,
            target.is_nullable,
            vec![left.r#type.clone()],
        ))),
        _ => return None,
    };
    Some(Element::init(value))
}

pub(super) fn convert_dict(left: &DictValue, target: &TypeValue, auto: bool) -> Option<Element> {
    let value = match target.kind {
        TypeBytecode::Any => Value::Dict(Box::new(left.clone())),
        TypeBytecode::Dict => {
            let target_key = target.contained.first()?;
            let target_val = target.contained.get(1)?;

            let Some(src_entries) = left.entries.as_ref() else {
                if !target.is_nullable {
                    return None;
                }
                return Some(Element::init(Value::Dict(Box::new(DictValue {
                    entries: None,
                    key_type: target_key.clone(),
                    value_type: target_val.clone(),
                }))));
            };

            if target_key.can_collect(&left.key_type)
                && target_val.can_collect(&left.value_type)
                && !changes_numbers(target_key, &left.key_type)
                && !changes_numbers(target_val, &left.value_type)
            {
                return Some(Element::init(Value::Dict(Box::new(left.clone()))));
            }

            let mut new_entries = HashMap::with_capacity(src_entries.len());
            for (k, v) in src_entries {
                let key_elem = Element::init(k.to_value());
                let converted_key = match convert(&key_elem, target_key, auto) {
                    Ok(c) => DictKey::from_value(&c.value).ok()?,
                    Err(_) => return None,
                };

                let val_elem = Element::init(v.clone());
                let converted_val = match convert(&val_elem, target_val, auto) {
                    Ok(c) => c.value,
                    Err(_) => return None,
                };

                new_entries.insert(converted_key, converted_val);
            }

            Value::Dict(Box::new(DictValue {
                entries: Some(new_entries),
                key_type: target_key.clone(),
                value_type: target_val.clone(),
            }))
        }
        TypeBytecode::Bool => {
            if auto {
                return None;
            }
            Value::Boolean(Some(
                left.entries
                    .as_ref()
                    .is_some_and(|entries| !entries.is_empty()),
            ))
        }
        TypeBytecode::String => {
            if auto {
                return None;
            }
            Value::String(repr_dict(left).map(Into::into))
        }
        TypeBytecode::Type => {
            if auto {
                return None;
            }
            Value::Type(Box::new(TypeValue::with_contained(
                TypeBytecode::Dict,
                target.is_nullable,
                vec![left.key_type.clone(), left.value_type.clone()],
            )))
        }
        _ => return None,
    };

    Some(Element::init(value))
}

/// An instance only converts to its own structure (or `any`); `as string` gives its
/// representation and `as bool` whether it is not null.
pub(super) fn convert_struct(left: &StructValue, target: &TypeValue, auto: bool) -> Option<Element> {
    let value = match target.kind {
        TypeBytecode::Any => Value::Struct(Box::new(left.clone())),
        TypeBytecode::Struct => {
            if target.struct_name.as_deref() != Some(&*left.name)
                || (left.fields.is_none() && !target.is_nullable)
            {
                return None;
            }
            Value::Struct(Box::new(left.clone()))
        }
        TypeBytecode::Bool if !auto => Value::Boolean(Some(left.fields.is_some())),
        TypeBytecode::String if !auto => Value::String(repr_struct(left).map(Into::into)),
        TypeBytecode::Type if !auto => {
            Value::Type(Box::new(TypeValue::structure(left.name.clone(), target.is_nullable)))
        }
        _ => return None,
    };
    Some(Element::init(value))
}
