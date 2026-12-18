use std::collections::{HashMap, HashSet};
use crate::bytecodes::TypeBytecode;
use crate::operations::repr::{repr_dict, repr_error, repr_list, repr_set, repr_struct, repr_type};
use crate::results::{Element, OperationResult, Signal};
use crate::utils::chars::character_to_utf8;
use crate::values::{ErrorValue, FunctionValue, ListValue, ReferenceValue, SetValue, StructValue, TypeValue, Value};
use crate::values::dict_value::{DictKey, DictValue};

pub fn convert(left: &Element, target: &TypeValue, auto: bool) -> OperationResult {
    let result = match &left.value {
        Value::Null => convert_null(target),
        Value::Integer(value) => convert_integer(*value, target, auto),
        Value::UnsignedInteger(value) => convert_unsigned_integer(*value, target, auto),
        Value::Float(value) => convert_float(*value, target, auto),
        Value::Boolean(value) => convert_boolean(*value, target, auto),
        Value::Character(value) => convert_character(*value, target, auto),
        Value::String(value) => convert_string(value.as_deref(), target, auto),
        Value::Error(value) => convert_error(value, target, auto),
        Value::Type(value) => convert_type(value, target, auto),
        Value::Reference(value) => convert_reference(value, target, auto),
        Value::List(value) => convert_list(value, target, auto),
        Value::Dict(value) => convert_dict(value, target, auto),
        Value::Function(value) => convert_function(value, target, auto),
        Value::Struct(value) => convert_struct(value, target, auto),
        Value::Set(value) => convert_set(value, target, auto),
    };

    match result {
        Some(element) => Ok(element),
        None => Err(Signal::conversion_operation_error(left, target)),
    }
}

fn convert_null(target: &TypeValue) -> Option<Element> {
    if !target.is_nullable {
        return None;
    }

    let value = match target.kind {
        TypeBytecode::Null | TypeBytecode::Any => Value::Null,
        TypeBytecode::Int => Value::Integer(None),
        TypeBytecode::UnsignedInt => Value::UnsignedInteger(None),
        TypeBytecode::Float => Value::Float(None),
        TypeBytecode::Bool => Value::Boolean(None),
        TypeBytecode::Char => Value::Character(None),
        TypeBytecode::String => Value::String(None),
        TypeBytecode::Error => Value::Error(Box::new(ErrorValue::empty_null())),
        TypeBytecode::Type => Value::Type(Box::new(TypeValue::new(
            TypeBytecode::Null,
            target.is_nullable,
        ))),
        TypeBytecode::Reference => {
            let inner = target.contained.first()?.clone();
            Value::Reference(Box::new(ReferenceValue {
                index: None,
                r#type: inner,
                path: Vec::new(),
            }))
        }
        TypeBytecode::List => {
            let inner = target.contained.first()?.clone();
            Value::List(Box::new(ListValue {
                items: None,
                r#type: inner,
            }))
        }
        TypeBytecode::Dict => {
            let key_type = target.contained.first()?.clone();
            let value_type = target.contained.get(1)?.clone();
            Value::Dict(Box::new(DictValue {
                entries: None,
                key_type,
                value_type,
            }))
        }
        TypeBytecode::Function => {
            target.contained.first()?;
            Value::Function(Box::new(FunctionValue {
                address: None,
                r#type: TypeValue::with_contained(
                    TypeBytecode::Function,
                    false,
                    target.contained.clone(),
                ),
            }))
        }
        TypeBytecode::Struct => Value::Struct(Box::new(StructValue {
            name: target.struct_name.clone()?,
            fields: None,
        })),
        TypeBytecode::Set => Value::Set(Box::new(SetValue::new(None, target.contained.first()?.clone()))),
    };
    Some(Element::init(value))
}

fn convert_integer(left: Option<i64>, target: &TypeValue, auto: bool) -> Option<Element> {
    if let Some(value) = left {
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Int => Value::Integer(Some(value)),
            TypeBytecode::UnsignedInt => {
                if value < 0 {
                    return None;
                }
                Value::UnsignedInteger(Some(value as u64))
            }
            TypeBytecode::Float => Value::Float(Some(value as f64)),
            TypeBytecode::Bool => Value::Boolean(Some(value != 0)),
            TypeBytecode::Char => {
                if value < 0 || value > i64::from(u32::MAX) {
                    return None;
                }
                Value::Character(Some(value as u32))
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::string(value.to_string())
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(
                    TypeBytecode::Int,
                    target.is_nullable,
                )))
            }
            _ => return None,
        };
        Some(Element::init(value))
    } else {
        if !target.is_nullable {
            return None;
        }
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Int => Value::Integer(None),
            TypeBytecode::UnsignedInt => Value::UnsignedInteger(None),
            TypeBytecode::Float => Value::Float(None),
            TypeBytecode::Bool => Value::Boolean(None),
            TypeBytecode::Char => Value::Character(None),
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::String(None)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::Int, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    }
}

fn convert_unsigned_integer(left: Option<u64>, target: &TypeValue, auto: bool) -> Option<Element> {
    if let Some(value) = left {
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::UnsignedInt => Value::UnsignedInteger(Some(value)),
            TypeBytecode::Int => {
                if value > i64::MAX as u64 {
                    return None;
                }
                Value::Integer(Some(value as i64))
            }
            TypeBytecode::Float => Value::Float(Some(value as f64)),
            TypeBytecode::Bool => Value::Boolean(Some(value != 0)),
            TypeBytecode::Char => {
                if value > u64::from(u32::MAX) {
                    return None;
                }
                Value::Character(Some(value as u32))
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::string(value.to_string())
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(
                    TypeBytecode::UnsignedInt,
                    target.is_nullable,
                )))
            }
            _ => return None,
        };
        Some(Element::init(value))
    } else {
        if !target.is_nullable {
            return None;
        }
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::UnsignedInt => Value::UnsignedInteger(None),
            TypeBytecode::Int => Value::Integer(None),
            TypeBytecode::Float => Value::Float(None),
            TypeBytecode::Bool => Value::Boolean(None),
            TypeBytecode::Char => Value::Character(None),
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::String(None)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::UnsignedInt, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    }
}

fn convert_float(left: Option<f64>, target: &TypeValue, auto: bool) -> Option<Element> {
    if let Some(value) = left {
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Float => Value::Float(Some(value)),
            TypeBytecode::Int => Value::Integer(Some(value as i64)),
            TypeBytecode::UnsignedInt => {
                if value < 0.0 {
                    return None;
                }
                Value::UnsignedInteger(Some(value as u64))
            }
            TypeBytecode::Bool => Value::Boolean(Some(value != 0.0)),
            TypeBytecode::Char => {
                if auto || value < 0.0 {
                    return None;
                }
                Value::Character(Some(value as u32))
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::string(value.to_string())
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(
                    TypeBytecode::Float,
                    target.is_nullable,
                )))
            }
            _ => return None,
        };
        Some(Element::init(value))
    } else {
        if !target.is_nullable {
            return None;
        }
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Float => Value::Float(None),
            TypeBytecode::Int => Value::Integer(None),
            TypeBytecode::UnsignedInt => Value::UnsignedInteger(None),
            TypeBytecode::Bool => Value::Boolean(None),
            TypeBytecode::Char => {
                if auto {
                    return None;
                }
                Value::Character(None)
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::String(None)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::Float, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    }
}

fn convert_boolean(left: Option<bool>, target: &TypeValue, auto: bool) -> Option<Element> {
    if let Some(value) = left {
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Bool => Value::Boolean(Some(value)),
            TypeBytecode::Int => Value::Integer(Some(i64::from(value))),
            TypeBytecode::UnsignedInt => Value::UnsignedInteger(Some(u64::from(value))),
            TypeBytecode::Float => Value::Float(Some(f64::from(u8::from(value)))),
            TypeBytecode::Char => {
                if auto {
                    return None;
                }
                Value::Character(Some(u32::from(value)))
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::string(value.to_string())
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(
                    TypeBytecode::Bool,
                    target.is_nullable,
                )))
            }
            _ => return None,
        };
        Some(Element::init(value))
    } else {
        if !target.is_nullable {
            return None;
        }
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Bool => Value::Boolean(None),
            TypeBytecode::Int => Value::Integer(None),
            TypeBytecode::UnsignedInt => Value::UnsignedInteger(None),
            TypeBytecode::Float => Value::Float(None),
            TypeBytecode::Char => {
                if auto {
                    return None;
                }
                Value::Character(None)
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::String(None)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::Bool, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    }
}

fn convert_character(left: Option<u32>, target: &TypeValue, auto: bool) -> Option<Element> {
    if let Some(value) = left {
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Char => Value::Character(Some(value)),
            TypeBytecode::Int => Value::Integer(Some(i64::from(value))),
            TypeBytecode::UnsignedInt => Value::UnsignedInteger(Some(u64::from(value))),
            TypeBytecode::Float => Value::Float(Some(f64::from(value))),
            TypeBytecode::Bool => {
                if auto {
                    return None;
                }
                Value::Boolean(Some(value != 0))
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                let mut buf = [0u8; 4];
                let s = character_to_utf8(value, &mut buf);
                Value::string(s)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(
                    TypeBytecode::Char,
                    target.is_nullable,
                )))
            }
            _ => return None,
        };
        Some(Element::init(value))
    } else {
        if !target.is_nullable {
            return None;
        }
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Char => Value::Character(None),
            TypeBytecode::Int => Value::Integer(None),
            TypeBytecode::UnsignedInt => Value::UnsignedInteger(None),
            TypeBytecode::Float => Value::Float(None),
            TypeBytecode::Bool => {
                if auto {
                    return None;
                }
                Value::Boolean(None)
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::String(None)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::Char, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    }
}

fn convert_string(left: Option<&str>, target: &TypeValue, auto: bool) -> Option<Element> {
    if let Some(value) = left {
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::String => Value::string(value),
            TypeBytecode::Bool => {
                if auto {
                    return None;
                }
                Value::Boolean(Some(!value.is_empty()))
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::String, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    } else {
        if !target.is_nullable {
            return None;
        }
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::String => Value::String(None),
            TypeBytecode::Bool => {
                if auto {
                    return None;
                }
                Value::Boolean(None)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::String, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    }
}

fn convert_error(left: &ErrorValue, target: &TypeValue, auto: bool) -> Option<Element> {
    if left.name.is_none()
        && !target.is_nullable
        && target.kind != TypeBytecode::Bool
        && target.kind != TypeBytecode::String
        && target.kind != TypeBytecode::Type
    {
        return None;
    }

    let value = match target.kind {
        TypeBytecode::Any | TypeBytecode::Error => Value::Error(Box::new(left.clone())),
        TypeBytecode::Bool => {
            if auto {
                return None;
            }
            Value::Boolean(Some(left.name.is_some()))
        }
        TypeBytecode::String => {
            if auto {
                return None;
            }
            Value::String(repr_error(left).map(Into::into))
        }
        TypeBytecode::Type => {
            if auto {
                return None;
            }
            Value::Type(Box::new(TypeValue::new(TypeBytecode::Error, false)))
        }
        _ => return None,
    };
    Some(Element::init(value))
}

fn convert_type(left: &TypeValue, target: &TypeValue, auto: bool) -> Option<Element> {
    let value = match target.kind {
        TypeBytecode::Any => Value::Type(Box::new(left.clone())),
        TypeBytecode::Type => Value::Type(Box::new(TypeValue::new(TypeBytecode::Type, false))),
        TypeBytecode::Bool => {
            if auto {
                return None;
            }
            Value::Boolean(Some(true))
        }
        TypeBytecode::String => {
            if auto {
                return None;
            }
            Value::string(repr_type(left))
        }
        _ => return None,
    };
    Some(Element::init(value))
}

fn convert_reference(left: &ReferenceValue, target: &TypeValue, auto: bool) -> Option<Element> {
    let value = match target.kind {
        TypeBytecode::Any => Value::Reference(Box::new(left.clone())),
        TypeBytecode::Reference => {
            let target_inner = target.contained.first()?;
            if left.index.is_none() && !target.is_nullable {
                return None;
            }
            if !target_inner.can_collect(&left.r#type) {
                return None;
            }
            Value::Reference(Box::new(left.clone()))
        }
        TypeBytecode::Bool => {
            if auto {
                return None;
            }
            Value::Boolean(Some(left.index.is_some()))
        }
        TypeBytecode::String => {
            if auto {
                return None;
            }
            Value::String(left.index.map(|idx| format!("@{idx}").into()))
        }
        TypeBytecode::Type => {
            if auto {
                return None;
            }
            Value::Type(Box::new(TypeValue::with_contained(
                TypeBytecode::Reference,
                target.is_nullable,
                vec![left.r#type.clone()],
            )))
        }
        _ => return None,
    };
    Some(Element::init(value))
}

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

fn convert_list(left: &ListValue, target: &TypeValue, auto: bool) -> Option<Element> {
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

fn convert_set(left: &SetValue, target: &TypeValue, auto: bool) -> Option<Element> {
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

fn convert_dict(left: &DictValue, target: &TypeValue, auto: bool) -> Option<Element> {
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

fn convert_function(left: &FunctionValue, target: &TypeValue, auto: bool) -> Option<Element> {
    let value = match target.kind {
        TypeBytecode::Any => Value::Function(Box::new(left.clone())),
        TypeBytecode::Function => {
            if left.address.is_none() && !target.is_nullable {
                return None;
            }
            let mut expected = target.clone();
            expected.is_nullable = left.r#type.is_nullable;
            if !expected.can_collect(&left.r#type) {
                return None;
            }
            Value::Function(Box::new(left.clone()))
        }
        TypeBytecode::Bool => {
            if auto {
                return None;
            }
            Value::Boolean(Some(left.address.is_some()))
        }
        TypeBytecode::String => {
            if auto {
                return None;
            }
            Value::String(
                left.address
                    .map(|address| format!("{}@{address}", left.r#type).into()),
            )
        }
        TypeBytecode::Type => {
            if auto {
                return None;
            }
            let mut signature = left.r#type.clone();
            signature.is_nullable = target.is_nullable;
            Value::Type(Box::new(signature))
        }
        _ => return None,
    };
    Some(Element::init(value))
}

/// An instance only converts to its own structure (or `any`); `as string` gives its
/// representation and `as bool` whether it is not null.
fn convert_struct(left: &StructValue, target: &TypeValue, auto: bool) -> Option<Element> {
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
