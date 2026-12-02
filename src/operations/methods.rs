//! Builtin methods that modify their receiver: `push`, `pop`, `insert`, `remove_at`,
//! `remove` and `clear` on lists, strings and dictionaries.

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

/// The receivers `method` accepts, for messages.
pub const fn receivers(method: BuiltinMethodBytecode) -> &'static str {
    use BuiltinMethodBytecode as M;
    match method {
        M::Push | M::Pop | M::Clear => "list, string or dict",
        M::Insert | M::RemoveAt => "list",
        M::Remove => "dict",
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
