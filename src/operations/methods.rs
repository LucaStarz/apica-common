//! Builtin methods that modify their receiver: `push`, `pop`, `insert`, `remove_at`,
//! `remove` and `clear` on lists, strings and dictionaries, `reverse`, `sort` and
//! `shuffle` on lists.

use std::cmp::Ordering;

use crate::bytecodes::BuiltinMethodBytecode;
use crate::constants::errors;
use crate::operations::{convert, repr, repr_type};
use crate::results::{Element, OperationResult, Signal};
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
            // Checked first: `sort_by` needs a total order.
            for pair in items.windows(2) {
                compare_values(&pair[0], &pair[1])?;
            }
            if let Some(first) = items.first() {
                compare_values(first, first)?;
            }
            items.sort_by(|a, b| compare_values(a, b).unwrap_or(Ordering::Equal));
            Value::Null
        }
        (Value::List(_), M::Shuffle) => {
            return Err(Signal::error(
                errors::METHOD_ERROR,
                "Method `shuffle` needs the random generator of the system",
            ));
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
        (Value::Dict(dict), M::Clear) => {
            dict.entries.as_mut().ok_or_else(|| Signal::null_method_error(name))?.clear();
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
            format!("Method `sort` cannot compare {} and {}", repr(&Element::init(a.clone())), repr(&Element::init(b.clone()))),
        )
    })
}

/// The receivers `method` accepts, for messages.
pub const fn receivers(method: BuiltinMethodBytecode) -> &'static str {
    use BuiltinMethodBytecode as M;
    match method {
        M::Push | M::Pop | M::Clear => "list, string or dict",
        M::Insert | M::RemoveAt | M::Reverse | M::Sort | M::Shuffle | M::RandomChoice => "list",
        M::Remove | M::Keys | M::Values | M::HasKey => "dict",
        M::Contains | M::IndexOf => "string or list",
        M::StartsWith | M::EndsWith | M::ToUpper | M::ToLower | M::Trim | M::Split | M::Replace
        | M::Substring => "string",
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
    fn strings() {
        let mut s = Value::string("ab");
        call_on_place(&mut s, M::Push, &[el(Value::string("cd"))]).unwrap();
        call_on_place(&mut s, M::Push, &[el(Value::Character(Some('é' as u32)))]).unwrap();
        assert_eq!(s, Value::string("abcdé"));
        assert_eq!(call_on_place(&mut s, M::Pop, &[]).unwrap().value, Value::Character(Some('é' as u32)));
        assert_eq!(s, Value::string("abcd"));
        assert_eq!(error_name(call_on_place(&mut s, M::Push, &[el(Value::Integer(Some(1)))])), errors::TYPE_ERROR);
        assert_eq!(error_name(call_on_place(&mut s, M::Insert, &[el(Value::Integer(Some(0))), el(Value::string("x"))])), errors::METHOD_ERROR);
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
}
