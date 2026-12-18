//! Builtin methods that modify their receiver: `push`, `pop`, `insert`, `removeAt`,
//! `remove` and `clear` on lists, strings and dictionaries, `reverse`, `sort`,
//! `shuffle`, `sortBy`, `extend` and `fill` on lists, `merge` on dictionaries.

use std::cmp::Ordering;

use crate::bytecodes::BuiltinMethodBytecode;
use crate::constants::errors;
use crate::operations::{convert, repr, repr_type};
use crate::results::{Element, OperationResult, Signal};
use crate::operations::read_methods::set_element;
use crate::values::dict_value::DictKey;
use crate::values::{TypeValue, Value};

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

/// Shuffles the list `target` in place (Fisher-Yates); `below(n)` is a uniform random
/// number in `[0, n)`.
pub fn shuffle(target: &mut Value, mut below: impl FnMut(u64) -> u64) -> OperationResult {
    match target {
        Value::List(list) => {
            let items = items(&mut list.items, "shuffle")?;
            for i in (1..items.len()).rev() {
                let j = below(i as u64 + 1) as usize;
                items.swap(i, j);
            }
            Ok(Element::init(Value::Null))
        }
        Value::Null => Err(Signal::null_method_error("shuffle")),
        _ => Err(Signal::error(errors::METHOD_ERROR, "Method `shuffle` is only available on list")),
    }
}

/// Sorts the list `target` in place by `keys`, the key of each of its elements in order.
/// Elements with equal keys keep their order.
pub fn sort_by_keys(target: &mut Value, keys: Vec<Value>) -> OperationResult {
    match target {
        Value::List(list) => {
            let items = items(&mut list.items, "sortBy")?;
            if items.len() != keys.len() {
                return Err(Signal::error(
                    errors::METHOD_ERROR,
                    "The function given to `sortBy` changed the length of the list",
                ));
            }
            for pair in keys.windows(2) {
                compare_values(&pair[0], &pair[1])?;
            }
            if let Some(first) = keys.first() {
                compare_values(first, first)?;
            }
            let mut keyed: Vec<(Value, Value)> = keys.into_iter().zip(std::mem::take(items)).collect();
            keyed.sort_by(|(a, _), (b, _)| compare_values(a, b).unwrap_or(Ordering::Equal));
            *items = keyed.into_iter().map(|(_, item)| item).collect();
            Ok(Element::init(Value::Null))
        }
        Value::Null => Err(Signal::null_method_error("sortBy")),
        _ => Err(Signal::error(errors::METHOD_ERROR, "Method `sortBy` is only available on list")),
    }
}

/// Order of two list elements for `sort`: numbers (`int`, `uint`, `float`) by value,
/// strings by their characters, then `char` and `bool` among themselves; `null` comes
/// first. A `TypeError` for values that do not compare (a string and a number…).
pub fn compare_values(a: &Value, b: &Value) -> Result<Ordering, Signal> {
    use Value as V;
    let number = |v: &Value| match v {
        V::Integer(Some(i)) => Some(*i as f64),
        V::UnsignedInteger(Some(u)) => Some(*u as f64),
        V::Float(Some(f)) => Some(*f),
        _ => None,
    };
    let ordering = match (a, b) {
        (a, b) if a.is_null() || b.is_null() => Some(b.is_null().cmp(&a.is_null())),
        (V::Integer(Some(x)), V::Integer(Some(y))) => Some(x.cmp(y)),
        (V::UnsignedInteger(Some(x)), V::UnsignedInteger(Some(y))) => Some(x.cmp(y)),
        (V::String(Some(x)), V::String(Some(y))) => Some(x.cmp(y)),
        (V::Character(Some(x)), V::Character(Some(y))) => Some(x.cmp(y)),
        (V::Boolean(Some(x)), V::Boolean(Some(y))) => Some(x.cmp(y)),
        _ => match (number(a), number(b)) {
            // NaN sorts last.
            (Some(x), Some(y)) => Some(x.total_cmp(&y)),
            _ => None,
        },
    };
    ordering.ok_or_else(|| {
        Signal::error(
            errors::TYPE_ERROR,
            format!("Cannot order {} and {}", repr(&Element::init(a.clone())), repr(&Element::init(b.clone()))),
        )
    })
}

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
mod tests {
    use super::*;
    use crate::bytecodes::TypeBytecode;
    use crate::values::ListValue;
    use crate::values::dict_value::DictValue;
    use BuiltinMethodBytecode as M;

    fn el(value: Value) -> Element {
        Element::init(value)
    }

    fn list(items: Vec<Value>, ty: TypeValue) -> Value {
        Value::List(Box::new(ListValue { items: Some(items), r#type: ty }))
    }

    fn error_name(result: OperationResult) -> String {
        match result {
            Err(signal) => match signal.value {
                Value::Error(e) => e.name.unwrap_or_default().to_string(),
                other => panic!("expected an error, got {other:?}"),
            },
            Ok(e) => panic!("expected an error, got {:?}", e.value),
        }
    }

    #[test]
    fn lists() {
        let float = TypeValue::new(TypeBytecode::Float, false);
        let mut l = list(vec![Value::Float(Some(1.0))], float);
        call_on_place(&mut l, M::Push, &[el(Value::Integer(Some(2)))]).unwrap();
        call_on_place(&mut l, M::Insert, &[el(Value::Integer(Some(0))), el(Value::Float(Some(0.5)))]).unwrap();
        call_on_place(&mut l, M::Insert, &[el(Value::UnsignedInteger(Some(3))), el(Value::Float(Some(3.0)))]).unwrap();
        assert_eq!(repr(&el(l.clone())), "[0.5, 1.0, 2.0, 3.0]");
        // A negative index counts from the end: -1 inserts before the last element.
        call_on_place(&mut l, M::Insert, &[el(Value::Integer(Some(-1))), el(Value::Float(Some(2.5)))]).unwrap();
        assert_eq!(repr(&el(l.clone())), "[0.5, 1.0, 2.0, 2.5, 3.0]");
        assert_eq!(call_on_place(&mut l, M::RemoveAt, &[el(Value::Integer(Some(-2)))]).unwrap().value, Value::Float(Some(2.5)));
        assert_eq!(call_on_place(&mut l, M::Pop, &[]).unwrap().value, Value::Float(Some(3.0)));
        assert_eq!(call_on_place(&mut l, M::RemoveAt, &[el(Value::Integer(Some(-1)))]).unwrap().value, Value::Float(Some(2.0)));
        assert_eq!(call_on_place(&mut l, M::RemoveAt, &[el(Value::Integer(Some(0)))]).unwrap().value, Value::Float(Some(0.5)));
        assert_eq!(repr(&el(l.clone())), "[1.0]");

        assert_eq!(error_name(call_on_place(&mut l, M::Push, &[el(Value::Null)])), errors::NULLABILITY_ERROR);
        assert_eq!(error_name(call_on_place(&mut l, M::Push, &[el(Value::string("x"))])), errors::TYPE_ERROR);
        assert_eq!(error_name(call_on_place(&mut l, M::RemoveAt, &[el(Value::Integer(Some(1)))])), errors::INDEX_OUT_OF_BOUNDS_ERROR);
        assert_eq!(error_name(call_on_place(&mut l, M::Insert, &[el(Value::Integer(Some(2))), el(Value::Float(Some(1.0)))])), errors::INDEX_OUT_OF_BOUNDS_ERROR);
        call_on_place(&mut l, M::Clear, &[]).unwrap();
        assert_eq!(error_name(call_on_place(&mut l, M::Pop, &[])), errors::INDEX_OUT_OF_BOUNDS_ERROR);
        assert_eq!(error_name(call_on_place(&mut l, M::Remove, &[el(Value::Integer(Some(0)))])), errors::METHOD_ERROR);

        // A nullable element type takes `null`.
        let mut nullable = list(Vec::new(), TypeValue::new(TypeBytecode::String, true));
        call_on_place(&mut nullable, M::Push, &[el(Value::Null)]).unwrap();
        assert_eq!(repr(&el(nullable)), "[null]");

        let mut null_list = Value::List(Box::new(ListValue { items: None, r#type: TypeValue::new(TypeBytecode::Int, false) }));
        assert_eq!(error_name(call_on_place(&mut null_list, M::Push, &[el(Value::Integer(Some(1)))])), errors::NULL_METHOD_ERROR);
    }

    #[test]
    fn reverse_sort_and_shuffle() {
        let int = TypeValue::new(TypeBytecode::Int, false);
        let ints = |v: &[i64]| list(v.iter().map(|i| Value::Integer(Some(*i))).collect(), int.clone());
        let mut l = ints(&[3, -1, 2]);
        call_on_place(&mut l, M::Sort, &[]).unwrap();
        assert_eq!(repr(&el(l.clone())), "[-1, 2, 3]");
        call_on_place(&mut l, M::Reverse, &[]).unwrap();
        assert_eq!(repr(&el(l.clone())), "[3, 2, -1]");

        let mut words = list(
            vec![Value::string("pear"), Value::String(None), Value::string("apple")],
            TypeValue::new(TypeBytecode::String, true),
        );
        call_on_place(&mut words, M::Sort, &[]).unwrap();
        assert_eq!(repr(&el(words)), "[null, apple, pear]");

        let mut floats = list(
            vec![Value::Float(Some(f64::NAN)), Value::Float(Some(0.5)), Value::Float(Some(-2.0))],
            TypeValue::new(TypeBytecode::Float, false),
        );
        call_on_place(&mut floats, M::Sort, &[]).unwrap();
        assert_eq!(repr(&el(floats)), "[-2.0, 0.5, NaN]");

        let mut mixed = list(vec![Value::Integer(Some(1)), Value::string("a")], TypeValue::new(TypeBytecode::Any, true));
        assert_eq!(error_name(call_on_place(&mut mixed, M::Sort, &[])), errors::TYPE_ERROR);
        let mut lists = list(vec![list(vec![], int.clone())], TypeValue::new(TypeBytecode::List, false));
        assert_eq!(error_name(call_on_place(&mut lists, M::Sort, &[])), errors::TYPE_ERROR, "a single element is checked too");
        assert_eq!(error_name(call_on_place(&mut Value::string("ab"), M::Reverse, &[])), errors::METHOD_ERROR);

        // A `below` always picking the first remaining index rotates the list.
        let mut l = ints(&[1, 2, 3, 4]);
        shuffle(&mut l, |_| 0).unwrap();
        assert_eq!(repr(&el(l.clone())), "[2, 3, 4, 1]");
        assert_eq!(error_name(call_on_place(&mut l, M::Shuffle, &[])), errors::METHOD_ERROR);
        assert_eq!(error_name(shuffle(&mut Value::Null, |_| 0)), errors::NULL_METHOD_ERROR);
    }

    #[test]
    fn sorting_by_keys() {
        let int = TypeValue::new(TypeBytecode::Int, false);
        let i = |v: i64| Value::Integer(Some(v));
        let mut l = list(vec![i(10), i(11), i(20), i(21)], int);
        // Elements with the same key keep their order.
        sort_by_keys(&mut l, vec![i(1), i(0), i(1), i(0)]).unwrap();
        assert_eq!(repr(&el(l.clone())), "[11, 21, 10, 20]");
        assert_eq!(error_name(sort_by_keys(&mut l, vec![i(1)])), errors::METHOD_ERROR);
        let mixed = vec![i(1), Value::string("a"), i(2), i(3)];
        assert_eq!(error_name(sort_by_keys(&mut l, mixed)), errors::TYPE_ERROR);
        assert_eq!(repr(&el(l.clone())), "[11, 21, 10, 20]", "a failure leaves the list as it was");
        assert_eq!(error_name(sort_by_keys(&mut Value::Null, vec![])), errors::NULL_METHOD_ERROR);
        assert_eq!(error_name(call_on_place(&mut l, M::SortBy, &[])), errors::METHOD_ERROR);
    }

    #[test]
    fn strings() {
        let mut s = Value::string("ab");
        call_on_place(&mut s, M::Push, &[el(Value::string("cd"))]).unwrap();
        call_on_place(&mut s, M::Push, &[el(Value::Character(Some('é' as u32)))]).unwrap();
        assert_eq!(s, Value::string("abcdé"));
        assert_eq!(call_on_place(&mut s, M::Pop, &[]).unwrap().value, Value::Character(Some('é' as u32)));
        assert_eq!(s, Value::string("abcd"));
        assert_eq!(error_name(call_on_place(&mut s, M::Push, &[el(Value::Integer(Some(1)))])), errors::TYPE_ERROR);
        call_on_place(&mut s, M::Insert, &[el(Value::Integer(Some(0))), el(Value::string("x"))]).unwrap();
        assert!(matches!(&s, Value::String(Some(t)) if t.starts_with('x')));
        call_on_place(&mut s, M::Clear, &[]).unwrap();
        assert_eq!(s, Value::string(""));
        assert_eq!(error_name(call_on_place(&mut s, M::Pop, &[])), errors::INDEX_OUT_OF_BOUNDS_ERROR);
        let mut null = Value::String(None);
        assert_eq!(error_name(call_on_place(&mut null, M::Push, &[el(Value::string("x"))])), errors::NULL_METHOD_ERROR);
    }

    #[test]
    fn dicts() {
        let mut entries = std::collections::HashMap::new();
        entries.insert(DictKey::String("a".into()), Value::Integer(Some(1)));
        entries.insert(DictKey::String("b".into()), Value::Integer(Some(2)));
        let mut d = Value::Dict(Box::new(DictValue {
            key_type: TypeValue::new(TypeBytecode::String, false),
            value_type: TypeValue::new(TypeBytecode::Int, false),
            entries: Some(entries),
        }));
        assert_eq!(call_on_place(&mut d, M::Remove, &[el(Value::string("a"))]).unwrap().value, Value::Integer(Some(1)));
        // A missing key gives `null`.
        assert_eq!(call_on_place(&mut d, M::Remove, &[el(Value::string("a"))]).unwrap().value, Value::Integer(None));
        assert_eq!(error_name(call_on_place(&mut d, M::Remove, &[el(Value::Float(Some(1.0)))])), errors::TYPE_ERROR);
        call_on_place(&mut d, M::Clear, &[]).unwrap();
        assert_eq!(call_on_place(&mut d, M::Clear, &[]).unwrap().value, Value::Null);
        assert!(matches!(&d, Value::Dict(d) if d.entries.as_ref().is_some_and(|e| e.is_empty())));
    }

    #[test]
    fn extending_filling_and_merging() {
        let float = TypeValue::new(TypeBytecode::Float, false);
        let int = TypeValue::new(TypeBytecode::Int, false);
        let mut l = list(vec![Value::Float(Some(1.0))], float.clone());
        let ints = list(vec![Value::Integer(Some(2)), Value::Integer(Some(3))], int.clone());
        call_on_place(&mut l, M::Extend, &[el(ints)]).unwrap();
        assert_eq!(repr(&el(l.clone())), "[1.0, 2.0, 3.0]");
        // A list that does not convert leaves the receiver as it was.
        let mixed = list(vec![Value::Integer(Some(4)), Value::string("x")], TypeValue::new(TypeBytecode::Any, true));
        assert_eq!(error_name(call_on_place(&mut l, M::Extend, &[el(mixed)])), errors::TYPE_ERROR);
        assert_eq!(repr(&el(l.clone())), "[1.0, 2.0, 3.0]");
        assert_eq!(error_name(call_on_place(&mut l, M::Extend, &[el(Value::Integer(Some(1)))])), errors::TYPE_ERROR);
        call_on_place(&mut l, M::Fill, &[el(Value::Integer(Some(0)))]).unwrap();
        assert_eq!(repr(&el(l.clone())), "[0.0, 0.0, 0.0]");
        assert_eq!(error_name(call_on_place(&mut l, M::Fill, &[el(Value::Null)])), errors::NULLABILITY_ERROR);

        let dict = |pairs: &[(&str, i64)]| {
            let entries = pairs.iter().map(|(k, v)| (DictKey::String((*k).into()), Value::Integer(Some(*v)))).collect();
            Value::Dict(Box::new(DictValue {
                key_type: TypeValue::new(TypeBytecode::String, false),
                value_type: int.clone(),
                entries: Some(entries),
            }))
        };
        let mut d = dict(&[("a", 1), ("b", 2)]);
        call_on_place(&mut d, M::Merge, &[el(dict(&[("b", 20), ("c", 30)]))]).unwrap();
        let Value::Dict(merged) = &d else { unreachable!() };
        let entries = merged.entries.as_ref().unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[&DictKey::String("b".into())], Value::Integer(Some(20)));
        assert_eq!(error_name(call_on_place(&mut d, M::Merge, &[el(Value::Null)])), errors::NULLABILITY_ERROR);
        assert_eq!(error_name(call_on_place(&mut d, M::Extend, &[el(Value::Null)])), errors::METHOD_ERROR);
    }
    #[test]
    fn lists_changed_since_0_14() {
        let int = TypeValue::new(TypeBytecode::Int, false);
        let ints = |values: &[i64]| list(values.iter().map(|v| Value::Integer(Some(*v))).collect(), int.clone());
        let i = |v: i64| el(Value::Integer(Some(v)));
        let mut l = ints(&[1, 2, 3, 2]);
        assert_eq!(call_on_place(&mut l, M::RemoveValue, &[i(2)]).unwrap().value, Value::Boolean(Some(true)));
        assert_eq!(call_on_place(&mut l, M::RemoveValue, &[i(9)]).unwrap().value, Value::Boolean(Some(false)));
        assert_eq!(repr(&el(l.clone())), "[1, 3, 2]");
        call_on_place(&mut l, M::Swap, &[i(0), i(-1)]).unwrap();
        assert_eq!(repr(&el(l.clone())), "[2, 3, 1]");
        call_on_place(&mut l, M::InsertAll, &[i(1), el(ints(&[7, 8]))]).unwrap();
        assert_eq!(repr(&el(l.clone())), "[2, 7, 8, 3, 1]");
        call_on_place(&mut l, M::RemoveRange, &[i(1), i(3)]).unwrap();
        assert_eq!(repr(&el(l.clone())), "[2, 3, 1]");
        assert_eq!(error_name(call_on_place(&mut l, M::RemoveRange, &[i(2), i(1)])), errors::INDEX_OUT_OF_BOUNDS_ERROR);
        call_on_place(&mut l, M::Resize, &[i(5), i(0)]).unwrap();
        assert_eq!(repr(&el(l.clone())), "[2, 3, 1, 0, 0]");
        call_on_place(&mut l, M::Resize, &[i(1), i(0)]).unwrap();
        assert_eq!(repr(&el(l.clone())), "[2]");
        assert_eq!(error_name(call_on_place(&mut l, M::Resize, &[i(-1), i(0)])), errors::ARGUMENT_ERROR);
    }
}
