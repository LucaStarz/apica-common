//! Builtin methods that modify their receiver: `push`, `pop`, `insert`, `removeAt`,
//! `remove` and `clear` on lists, strings and dictionaries, `reverse`, `sort`,
//! `shuffle`, `sortBy`, `extend` and `fill` on lists, `merge` on dictionaries.

mod sorting;

use std::cmp::Ordering;
use crate::bytecodes::BuiltinMethodBytecode;
use crate::constants::errors;
use crate::operations::{convert, repr, repr_type};
use crate::results::{Element, OperationResult, Signal};
use crate::operations::builtins::read_methods::set_element;
use crate::values::dict_value::DictKey;
use crate::values::{TypeValue, Value};

pub use sorting::{compare_values, shuffle, sort_by_keys};

/// Calls `method` on `target`, which it modifies, with `args`; returns the method's
/// result (`null` when it has none).
pub fn call_on_place(target: &mut Value, method: BuiltinMethodBytecode, args: &[Element]) -> OperationResult {
    use BuiltinMethodBytecode as M;
    let name = method.source_name();
    let arg = |i: usize| {
        args.get(i).ok_or_else(|| {
            Signal::error(errors::ARGUMENT_ERROR, format!("Missing argument #{} of `{name}`", i + 1))
        })
    };
    let result = match (target, method) {
        (Value::List(list), M::Push) => {
            let value = element_of(arg(0)?, &list.r#type, name)?;
            items(&mut list.items, name)?.push(value);
            Value::Null
        }
        (Value::List(list), M::Insert) => {
            let value = element_of(arg(1)?, &list.r#type, name)?;
            let items = items(&mut list.items, name)?;
            let index = position(arg(0)?, items.len(), true, name)?;
            items.insert(index, value);
            Value::Null
        }
        (Value::List(list), M::Pop) => items(&mut list.items, name)?
            .pop()
            .ok_or_else(|| empty_error("list", name))?,
        (Value::List(list), M::RemoveAt) => {
            let items = items(&mut list.items, name)?;
            let index = position(arg(0)?, items.len(), false, name)?;
            items.remove(index)
        }
        (Value::List(list), M::Clear) => {
            items(&mut list.items, name)?.clear();
            Value::Null
        }
        (Value::List(list), M::Reverse) => {
            items(&mut list.items, name)?.reverse();
            Value::Null
        }
        (Value::List(list), M::Sort) => {
            let items = items(&mut list.items, name)?;
            // Checked first: `sortBy` needs a total order.
            for pair in items.windows(2) {
                compare_values(&pair[0], &pair[1])?;
            }
            if let Some(first) = items.first() {
                compare_values(first, first)?;
            }
            items.sort_by(|a, b| compare_values(a, b).unwrap_or(Ordering::Equal));
            Value::Null
        }
        (Value::List(list), M::Extend) => {
            let added = match &arg(0)?.value {
                Value::List(other) => other.items.as_ref().ok_or_else(Signal::not_nullable_operation_error)?,
                Value::Null => return Err(Signal::not_nullable_operation_error()),
                _ => return Err(Signal::error(errors::TYPE_ERROR, "Method `extend` takes a list")),
            };
            // Converted first: a failure leaves the list as it was.
            let added = added
                .iter()
                .map(|v| element_of(&Element::init(v.clone()), &list.r#type, name))
                .collect::<Result<Vec<_>, _>>()?;
            items(&mut list.items, name)?.extend(added);
            Value::Null
        }
        (Value::List(list), M::Fill) => {
            let value = element_of(arg(0)?, &list.r#type, name)?;
            for item in items(&mut list.items, name)? {
                *item = value.clone();
            }
            Value::Null
        }
        (Value::List(_), M::Shuffle) => {
            return Err(Signal::error(
                errors::METHOD_ERROR,
                "Method `shuffle` needs the random generator of the system",
            ));
        }
        (Value::List(_), M::SortBy) => {
            return Err(Signal::error(
                errors::METHOD_ERROR,
                "Method `sortBy` needs the virtual machine to call its function",
            ));
        }

        (Value::List(list), M::RemoveValue) => {
            let needle = arg(0)?;
            let items = items(&mut list.items, name)?;
            let found = items.iter().position(|v| {
                crate::operations::equals(&Element::init(v.clone()), needle)
                    .is_ok_and(|e| matches!(e.value, Value::Boolean(Some(true))))
            });
            if let Some(index) = found {
                items.remove(index);
            }
            Value::Boolean(Some(found.is_some()))
        }
        (Value::List(list), M::Swap) => {
            let items = items(&mut list.items, name)?;
            let i = position(arg(0)?, items.len(), false, name)?;
            let j = position(arg(1)?, items.len(), false, name)?;
            items.swap(i, j);
            Value::Null
        }
        (Value::List(list), M::RemoveRange) => {
            let items = items(&mut list.items, name)?;
            let start = position(arg(0)?, items.len(), true, name)?;
            let end = position(arg(1)?, items.len(), true, name)?;
            if start > end {
                return Err(Signal::error(
                    errors::INDEX_OUT_OF_BOUNDS_ERROR,
                    format!("Invalid range in `{name}`: start {start} is after end {end}"),
                ));
            }
            items.drain(start..end);
            Value::Null
        }
        (Value::List(list), M::InsertAll) => {
            let added = match &arg(1)?.value {
                Value::List(other) => other.items.as_ref().ok_or_else(Signal::not_nullable_operation_error)?,
                Value::Null => return Err(Signal::not_nullable_operation_error()),
                _ => return Err(Signal::error(errors::TYPE_ERROR, "Method `insertAll` takes a list")),
            };
            let added = added
                .iter()
                .map(|v| element_of(&Element::init(v.clone()), &list.r#type, name))
                .collect::<Result<Vec<_>, _>>()?;
            let items = items(&mut list.items, name)?;
            let index = position(arg(0)?, items.len(), true, name)?;
            items.splice(index..index, added);
            Value::Null
        }
        (Value::List(list), M::Resize) => {
            let length = match arg(0)?.value {
                Value::UnsignedInteger(Some(u)) => u,
                Value::Integer(Some(i)) if i >= 0 => i as u64,
                Value::Integer(Some(i)) => {
                    return Err(Signal::error(
                        errors::ARGUMENT_ERROR,
                        format!("Method `resize` cannot take a negative length ({i})"),
                    ));
                }
                _ => return Err(Signal::error(errors::TYPE_ERROR, "Method `resize` expects an <int> or a <uint>")),
            };
            if length > MAX_RESIZED_LENGTH {
                return Err(Signal::error(
                    errors::ARGUMENT_ERROR,
                    format!("Method `resize` cannot make a list of more than {MAX_RESIZED_LENGTH} elements"),
                ));
            }
            let value = element_of(arg(1)?, &list.r#type, name)?;
            items(&mut list.items, name)?.resize(length as usize, value);
            Value::Null
        }

        (Value::String(text), M::Insert) => {
            let current = text.as_mut().ok_or_else(|| Signal::null_method_error(name))?;
            let added = match &arg(1)?.value {
                Value::String(Some(s)) => s.to_string(),
                Value::Character(Some(c)) => char::from_u32(*c).map(String::from).unwrap_or_default(),
                Value::Null | Value::String(None) | Value::Character(None) => {
                    return Err(Signal::not_nullable_operation_error());
                }
                _ => {
                    return Err(Signal::error(
                        errors::TYPE_ERROR,
                        "Method `insert` of a string takes a <string> or a <char>",
                    ));
                }
            };
            let mut chars: Vec<char> = current.chars().collect();
            let index = position(arg(0)?, chars.len(), true, name)?;
            chars.splice(index..index, added.chars());
            *current = chars.into_iter().collect::<String>().into();
            Value::Null
        }
        (Value::String(text), M::Push) => {
            let text = text.as_mut().ok_or_else(|| Signal::null_method_error(name))?;
            let added = match &arg(0)?.value {
                Value::String(Some(s)) => s.to_string(),
                Value::Character(Some(c)) => char::from_u32(*c).map(String::from).unwrap_or_default(),
                Value::Null | Value::String(None) | Value::Character(None) => {
                    return Err(Signal::not_nullable_operation_error());
                }
                _ => {
                    return Err(Signal::error(
                        errors::TYPE_ERROR,
                        "Method `push` of a string takes a <string> or a <char>",
                    ));
                }
            };
            *text = format!("{text}{added}").into();
            Value::Null
        }
        (Value::String(text), M::Pop) => {
            let current = text.as_mut().ok_or_else(|| Signal::null_method_error(name))?;
            let mut chars = current.to_string();
            let last = chars.pop().ok_or_else(|| empty_error("string", name))?;
            *current = chars.into();
            Value::Character(Some(last as u32))
        }
        (Value::String(text), M::Clear) => {
            let text = text.as_mut().ok_or_else(|| Signal::null_method_error(name))?;
            *text = "".into();
            Value::Null
        }

        (Value::Dict(dict), M::Remove) => {
            let entries = dict.entries.as_mut().ok_or_else(|| Signal::null_method_error(name))?;
            let key = dict_key(arg(0)?, &dict.key_type)?;
            match entries.remove(&key) {
                Some(value) => value,
                None => {
                    let mut nullable = dict.value_type.clone();
                    nullable.is_nullable = true;
                    convert(&Element::init(Value::Null), &nullable, true)?.value
                }
            }
        }
        (Value::Dict(dict), M::Merge) => {
            let other = match &arg(0)?.value {
                Value::Dict(other) => other.entries.as_ref().ok_or_else(Signal::not_nullable_operation_error)?,
                Value::Null => return Err(Signal::not_nullable_operation_error()),
                _ => return Err(Signal::error(errors::TYPE_ERROR, "Method `merge` takes a dict")),
            };
            // Converted first: a failure leaves the dictionary as it was.
            let mut added = Vec::with_capacity(other.len());
            for (key, value) in other {
                let key = dict_key(&Element::init(key.to_value()), &dict.key_type)?;
                added.push((key, element_of(&Element::init(value.clone()), &dict.value_type, name)?));
            }
            let entries = dict.entries.as_mut().ok_or_else(|| Signal::null_method_error(name))?;
            entries.extend(added);
            Value::Null
        }
        (Value::Dict(dict), M::Clear) => {
            dict.entries.as_mut().ok_or_else(|| Signal::null_method_error(name))?.clear();
            Value::Null
        }

        (Value::Set(set), M::Add | M::Remove) => {
            let key = set_element(arg(0)?, &set.r#type, name)?;
            let items = set.items.as_mut().ok_or_else(|| Signal::null_method_error(name))?;
            // Whether the set changed.
            Value::Boolean(Some(if method == M::Add { items.insert(key) } else { items.remove(&key) }))
        }
        (Value::Set(set), M::Clear) => {
            set.items.as_mut().ok_or_else(|| Signal::null_method_error(name))?.clear();
            Value::Null
        }
        (Value::Set(set), M::Extend) => {
            let values: Vec<Value> = match &arg(0)?.value {
                Value::Set(other) => other.sorted_values().ok_or_else(Signal::not_nullable_operation_error)?,
                Value::List(other) => other.items.clone().ok_or_else(Signal::not_nullable_operation_error)?,
                _ => return Err(Signal::error(errors::TYPE_ERROR, "Method `extend` of a set takes a set or a list")),
            };
            // Converted first: a failure leaves the set as it was.
            let added = values
                .into_iter()
                .map(|value| set_element(&Element::init(value), &set.r#type, name))
                .collect::<Result<Vec<_>, _>>()?;
            set.items.as_mut().ok_or_else(|| Signal::null_method_error(name))?.extend(added);
            Value::Null
        }

        (Value::Null, _) => return Err(Signal::null_method_error(name)),
        (_, method) => {
            return Err(Signal::error(
                errors::METHOD_ERROR,
                format!("Method `{}` is only available on {}", method.source_name(), receivers(method)),
            ));
        }
    };
    Ok(Element::init(result))
}

/// Longest list `resize` makes.
const MAX_RESIZED_LENGTH: u64 = 1 << 24;

/// The receivers `method` accepts, for messages.
pub const fn receivers(method: BuiltinMethodBytecode) -> &'static str {
    use BuiltinMethodBytecode as M;
    match method {
        M::Clear => "list, dict or set",
        M::Extend => "list or set",
        M::Add | M::IsSubsetOf => "set",
        M::Push | M::Pop => "list, string or dict",
        M::RemoveAt | M::Reverse | M::Sort | M::Shuffle | M::RandomChoice | M::Join
        | M::Slice | M::First | M::Last | M::Min | M::Max | M::Fill
        | M::Map | M::Filter | M::Find | M::Any | M::All | M::SortBy
        | M::Reduce | M::Zip | M::GroupBy | M::Distinct | M::FindIndex | M::FindLast | M::CountWhere
        | M::RemoveWhere | M::RemoveValue | M::Swap | M::GetOr | M::RemoveRange | M::InsertAll
        | M::Sorted | M::Shuffled | M::SortWith | M::Resize => "list",
        M::Union | M::Intersect | M::Except => "list or set",
        M::Sum => "list of numbers",
        M::Remove => "dict or set",
        M::Keys | M::Values | M::HasKey | M::Get | M::Merge => "dict",
        M::Contains => "string, list or set",
        M::IndexOf | M::LastIndexOf | M::Count | M::Insert | M::Reversed => "string or list",
        M::IsDigit | M::IsAlpha | M::IsWhitespace | M::IsAlphanumeric | M::IsUpper | M::IsLower => "char or string",
        M::CodePoint => "char",
        M::Next | M::Previous => "enumeration member",
        M::StartsWith | M::EndsWith | M::ToUpper | M::ToLower | M::Trim | M::Split | M::Replace
        | M::Substring | M::Deserialize | M::Repeat | M::PadLeft | M::PadRight | M::CharAt
        | M::Chars | M::TrimStart | M::TrimEnd | M::ToInt | M::ToUint | M::ToFloat | M::Capitalize
        | M::ToTitleCase | M::Lines | M::Words | M::RemovePrefix | M::RemoveSuffix | M::ReplaceFirst
        | M::EqualsIgnoreCase | M::Compare | M::Truncate | M::Center | M::Matches | M::FindAll => "string",
        M::Serialize => "any value but a function, a reference, a type or an error",
        _ => "string, list or dict",
    }
}

fn items<'a>(items: &'a mut Option<Vec<Value>>, name: &str) -> Result<&'a mut Vec<Value>, Signal> {
    items.as_mut().ok_or_else(|| Signal::null_method_error(name))
}

fn empty_error(kind: &str, name: &str) -> Signal {
    Signal::error(errors::INDEX_OUT_OF_BOUNDS_ERROR, format!("Method `{name}` called on an empty {kind}"))
}

/// `value` converted to the element type `ty` of a list.
fn element_of(value: &Element, ty: &TypeValue, name: &str) -> Result<Value, Signal> {
    if value.value.is_null() && !ty.is_nullable {
        return Err(Signal::not_nullable_operation_error());
    }
    convert(value, ty, true).map(|e| e.value).map_err(|_| {
        Signal::error(
            errors::TYPE_ERROR,
            format!("Method `{name}` expects {}, got {}", repr_type(ty), repr(value)),
        )
    })
}

/// Index `arg` in a list of `len` elements, counting from the end when negative;
/// `len` itself (after the last element) when `after_last` allows it.
fn position(arg: &Element, len: usize, after_last: bool, name: &str) -> Result<usize, Signal> {
    let raw = match arg.value {
        Value::Integer(Some(i)) => i128::from(i),
        Value::UnsignedInteger(Some(u)) => i128::from(u),
        Value::Null | Value::Integer(None) | Value::UnsignedInteger(None) => {
            return Err(Signal::null_operation_error(name));
        }
        _ => return Err(Signal::error(errors::INDEX_ERROR, "Index must be an <int> or a <uint>")),
    };
    let len = len as i128;
    let resolved = if raw < 0 { len + raw } else { raw };
    let end = if after_last { len + 1 } else { len };
    if resolved < 0 || resolved >= end {
        return Err(Signal::error(
            errors::INDEX_OUT_OF_BOUNDS_ERROR,
            format!("Index {raw} out of bounds in `{name}`"),
        ));
    }
    Ok(resolved as usize)
}

fn dict_key(key: &Element, key_type: &TypeValue) -> Result<DictKey, Signal> {
    let raw = DictKey::from_value(&key.value)?;
    let converted = convert(&Element::init(raw.to_value()), key_type, true).map_err(|_| {
        Signal::error(
            errors::TYPE_ERROR,
            format!("Invalid key type for dictionary expecting {}", repr_type(key_type)),
        )
    })?;
    DictKey::from_value(&converted.value)
}

#[cfg(test)]
mod tests;
