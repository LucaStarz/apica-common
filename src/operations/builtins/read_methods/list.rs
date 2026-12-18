//! The methods of the lists.

use std::collections::{HashMap, HashSet};
use crate::bytecodes::{BuiltinMethodBytecode, TypeBytecode};
use crate::constants::errors;
use crate::operations::common::equals_value;
use crate::results::{Element, Signal};
use crate::values::{ListValue, TypeValue, Value};
use crate::values::dict_value::{DictKey, DictValue};
use super::{method_arg, wrong_receiver};
use super::text::{char_position, checked_text, text_arg};

/// Items and element type of a list receiver.
pub fn receiver_list(receiver: &Element, method: BuiltinMethodBytecode) -> Result<(&Vec<Value>, &TypeValue), Signal> {
    match &receiver.value {
        Value::List(list) => match &list.items {
            Some(items) => Ok((items, &list.r#type)),
            None => Err(Signal::null_method_error(method.source_name())),
        },
        _ => Err(wrong_receiver(receiver, method)),
    }
}

/// The methods of the lists.
pub(super) fn list_method(receiver: &Element, method: BuiltinMethodBytecode, args: &[Element]) -> Result<Value, Signal> {
    use BuiltinMethodBytecode as M;
    Ok(match method {
        M::Join => {
            let items = receiver_list(receiver, method)?.0;
            let separator = text_arg(method_arg(args, 0, method)?, method)?;
            let text_type = TypeValue::new(TypeBytecode::String, false);
            let mut parts = Vec::with_capacity(items.len());
            for item in items {
                // Like `as string`; a null element is written `null`.
                let part = match crate::operations::convert(&Element::init(item.clone()), &text_type, false) {
                    Ok(Element { value: Value::String(Some(s)), .. }) => s.to_string(),
                    _ if item.is_null() => "null".to_string(),
                    _ => crate::operations::repr(&Element::init(item.clone())),
                };
                parts.push(part);
            }
            checked_text(parts.join(&separator), method)?
        }
        M::Slice => {
            let (items, r#type) = receiver_list(receiver, method)?;
            let start = char_position(method_arg(args, 0, method)?, items.len(), method)?;
            let end = char_position(method_arg(args, 1, method)?, items.len(), method)?;
            if start > end {
                return Err(Signal::error(
                    errors::INDEX_OUT_OF_BOUNDS_ERROR,
                    format!("Invalid range in `slice`: start {start} is after end {end}"),
                ));
            }
            Value::List(Box::new(ListValue { items: Some(items[start..end].to_vec()), r#type: r#type.clone() }))
        }
        M::First | M::Last | M::Min | M::Max => {
            let (items, r#type) = receiver_list(receiver, method)?;
            let found = match method {
                M::First => items.first(),
                M::Last => items.last(),
                _ => {
                    for item in items {
                        // Checked first, like `sort`.
                        crate::operations::builtins::methods::compare_values(item, item)?;
                    }
                    let mut best: Option<&Value> = None;
                    for item in items {
                        let better = match best {
                            None => true,
                            Some(current) => {
                                let order = crate::operations::builtins::methods::compare_values(item, current)?;
                                if method == M::Min { order.is_lt() } else { order.is_gt() }
                            }
                        };
                        if better {
                            best = Some(item);
                        }
                    }
                    best
                }
            };
            match found {
                Some(value) => value.clone(),
                // An empty list: `null` of the element type.
                None => {
                    let mut nullable = r#type.clone();
                    nullable.is_nullable = true;
                    crate::operations::convert(&Element::init(Value::Null), &nullable, true)?.value
                }
            }
        }
        M::Sum => {
            use TypeBytecode as T;
            let (items, r#type) = receiver_list(receiver, method)?;
            let mut total = match r#type.kind {
                T::Int => Value::Integer(Some(0)),
                T::UnsignedInt => Value::UnsignedInteger(Some(0)),
                T::Float => Value::Float(Some(0.0)),
                // `list<any>`: its first element gives the kind.
                T::Any => match items.first() {
                    Some(Value::Integer(_)) => Value::Integer(Some(0)),
                    Some(Value::UnsignedInteger(_)) => Value::UnsignedInteger(Some(0)),
                    _ => Value::Float(Some(0.0)),
                },
                _ => return Err(wrong_receiver(receiver, method)),
            };
            for item in items {
                if !matches!(item, Value::Integer(Some(_)) | Value::UnsignedInteger(Some(_)) | Value::Float(Some(_))) {
                    if item.is_null() {
                        return Err(Signal::null_operation_error("sum"));
                    }
                    return Err(Signal::error(
                        errors::TYPE_ERROR,
                        format!("Method `sum` cannot add {}", crate::operations::repr(&Element::init(item.clone()))),
                    ));
                }
                total = crate::operations::add(&Element::init(total), &Element::init(item.clone()))?.value;
            }
            total
        }
        M::Distinct => {
            let (items, r#type) = receiver_list(receiver, method)?;
            // The elements that can be the key of a dict are found at once; the others (floats,
            // lists, instances, null) are compared one by one.
            let mut keys = HashSet::new();
            let mut others: Vec<&Value> = Vec::new();
            let mut kept = Vec::new();
            for item in items {
                let is_new = match DictKey::from_value(item) {
                    // A `list<any>` can hold `1` and `1u`, which are equal.
                    Ok(key) if r#type.kind != TypeBytecode::Any => keys.insert(key),
                    _ => {
                        let is_new = !others.iter().any(|other| equals_value(other, item) == Some(true));
                        if is_new {
                            others.push(item);
                        }
                        is_new
                    }
                };
                if is_new {
                    kept.push(item.clone());
                }
            }
            Value::List(Box::new(ListValue { items: Some(kept), r#type: r#type.clone() }))
        }
        M::GetOr => {
            let (items, r#type) = receiver_list(receiver, method)?;
            let default = method_arg(args, 1, method)?;
            let found = match method_arg(args, 0, method)?.value {
                Value::Integer(Some(i)) if i < 0 => items.len().checked_sub(i.unsigned_abs() as usize).map(|i| &items[i]),
                Value::Integer(Some(i)) => items.get(i as usize),
                Value::UnsignedInteger(Some(u)) => usize::try_from(u).ok().and_then(|u| items.get(u)),
                Value::Null | Value::Integer(None) | Value::UnsignedInteger(None) => {
                    return Err(Signal::null_operation_error(method.source_name()));
                }
                _ => return Err(Signal::error(errors::INDEX_ERROR, "Index must be an <int> or a <uint>")),
            };
            match found {
                Some(value) => value.clone(),
                None => element_value(default, r#type, method)?,
            }
        }
        M::Sorted => {
            let (items, r#type) = receiver_list(receiver, method)?;
            let mut copy = list_value(items.clone(), r#type);
            crate::operations::builtins::methods::call_on_place(&mut copy, M::Sort, &[])?;
            copy
        }
        M::Union | M::Intersect | M::Except => {
            let (items, r#type) = receiver_list(receiver, method)?;
            let other = match &method_arg(args, 0, method)?.value {
                Value::List(other) => other.items.as_ref().ok_or_else(Signal::not_nullable_operation_error)?,
                Value::Null => return Err(Signal::not_nullable_operation_error()),
                _ => {
                    return Err(Signal::error(
                        errors::TYPE_ERROR,
                        format!("Method `{}` takes a list", method.source_name()),
                    ));
                }
            };
            let contains = |list: &[Value], item: &Value| list.iter().any(|v| equals_value(v, item) == Some(true));
            let mut kept: Vec<Value> = Vec::new();
            for item in items {
                let keep = match method {
                    M::Union => true,
                    M::Intersect => contains(other, item),
                    _ => !contains(other, item),
                };
                if keep && !contains(&kept, item) {
                    kept.push(item.clone());
                }
            }
            if method == M::Union {
                for item in other {
                    let item = element_value(&Element::init(item.clone()), r#type, method)?;
                    if !contains(&kept, &item) {
                        kept.push(item);
                    }
                }
            }
            list_value(kept, r#type)
        }
        _ => unreachable!("routed by the caller"),
    })
}

pub(super) fn list_value(items: Vec<Value>, r#type: &TypeValue) -> Value {
    Value::List(Box::new(ListValue { items: Some(items), r#type: r#type.clone() }))
}

/// `value` as an element of type `ty`, for `getOr` and `union`.
fn element_value(value: &Element, ty: &TypeValue, method: BuiltinMethodBytecode) -> Result<Value, Signal> {
    if value.value.is_null() && !ty.is_nullable {
        return Err(Signal::not_nullable_operation_error());
    }
    crate::operations::convert(value, ty, true).map(|e| e.value).map_err(|_| {
        Signal::error(
            errors::TYPE_ERROR,
            format!(
                "Method `{}` expects {}, got {}",
                method.source_name(),
                crate::operations::repr_type(ty),
                crate::operations::repr(value)
            ),
        )
    })
}

/// The dict `groupBy` makes: the elements of a list under the key computed for each one, in
/// the order of the list.
pub fn group_by_keys(
    items: Vec<Value>,
    keys: Vec<Value>,
    element_type: TypeValue,
    key_type: TypeValue,
) -> Result<Value, Signal> {
    let mut groups: HashMap<DictKey, Vec<Value>> = HashMap::new();
    for (item, key) in items.into_iter().zip(&keys) {
        let key = DictKey::from_value(key).map_err(|_| {
            Signal::error(
                errors::TYPE_ERROR,
                format!(
                    "The function given to `groupBy` must return a non-null int, uint, bool, char or string, got {}",
                    crate::operations::repr_value(key)
                ),
            )
        })?;
        groups.entry(key).or_default().push(item);
    }
    let value_type = TypeValue::with_contained(TypeBytecode::List, false, vec![element_type.clone()]);
    let list = |items| Value::List(Box::new(ListValue { items: Some(items), r#type: element_type.clone() }));
    Ok(Value::Dict(Box::new(DictValue {
        key_type,
        value_type,
        entries: Some(groups.into_iter().map(|(key, items)| (key, list(items))).collect()),
    })))
}
