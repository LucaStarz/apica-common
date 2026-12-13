//! The builtin methods that read their receiver: the virtual machine runs them, and the compiler
//! computes the calls on known values.

use std::collections::{HashMap, HashSet};

use crate::bytecodes::{BuiltinMethodBytecode, TypeBytecode};
use crate::constants::errors;
use crate::operations::common::equals_value;
use crate::operations::functions::{parse_float, parse_int, parse_uint};
use crate::results::{Element, OperationResult, Signal};
use crate::values::dict_value::{DictKey, DictValue};
use crate::values::{ListValue, TypeValue, Value};

/// Argument `index` of the method `name`.
fn method_arg(args: &[Element], index: usize, method: BuiltinMethodBytecode) -> Result<&Element, Signal> {
    args.get(index).ok_or_else(|| {
        Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Missing argument #{} of `{}`", index + 1, method.source_name()),
        )
    })
}

/// Error of a method called on a value it does not take.
fn wrong_receiver(receiver: &Element, method: BuiltinMethodBytecode) -> Signal {
    let name = method.source_name();
    if receiver.value.is_null() {
        return Signal::null_method_error(name);
    }
    Signal::error(
        errors::METHOD_ERROR,
        format!(
            "Method `{name}` is only available on {}",
            crate::operations::methods::receivers(method)
        ),
    )
}

fn receiver_str(receiver: &Element, method: BuiltinMethodBytecode) -> Result<&str, Signal> {
    match &receiver.value {
        Value::String(Some(s)) => Ok(s),
        _ => Err(wrong_receiver(receiver, method)),
    }
}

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

fn receiver_dict(receiver: &Element, method: BuiltinMethodBytecode) -> Result<&DictValue, Signal> {
    match &receiver.value {
        Value::Dict(dict) if dict.entries.is_some() => Ok(dict),
        Value::Dict(_) => Err(Signal::null_method_error(method.source_name())),
        _ => Err(wrong_receiver(receiver, method)),
    }
}

/// A `string` or `char` argument of a string method.
fn text_arg(el: &Element, method: BuiltinMethodBytecode) -> Result<String, Signal> {
    match &el.value {
        Value::String(Some(s)) => Ok(s.to_string()),
        Value::Character(Some(c)) => Ok(char::from_u32(*c).map(String::from).unwrap_or_default()),
        Value::Null | Value::String(None) | Value::Character(None) => Err(Signal::not_nullable_operation_error()),
        _ => Err(Signal::error(
            errors::TYPE_ERROR,
            format!("Method `{}` expects a <string> or a <char>", method.source_name()),
        )),
    }
}

/// Character index `arg` in a text of `len` characters, from the end when negative;
/// `len` (the end) included.
fn char_position(arg: &Element, len: usize, method: BuiltinMethodBytecode) -> Result<usize, Signal> {
    let raw = match arg.value {
        Value::Integer(Some(i)) => i128::from(i),
        Value::UnsignedInteger(Some(u)) => i128::from(u),
        _ => return Err(Signal::error(errors::INDEX_ERROR, "Index must be an <int> or a <uint>")),
    };
    let len = len as i128;
    let resolved = if raw < 0 { len + raw } else { raw };
    if !(0..=len).contains(&resolved) {
        return Err(Signal::error(
            errors::INDEX_OUT_OF_BOUNDS_ERROR,
            format!("Index {raw} out of bounds in `{}`", method.source_name()),
        ));
    }
    Ok(resolved as usize)
}

/// Whether two values are equal for `contains` and `indexOf`, like `==`.
fn values_equal(a: &Value, b: &Element) -> bool {
    crate::operations::equals(&Element::init(a.clone()), b)
        .is_ok_and(|e| matches!(e.value, Value::Boolean(Some(true))))
}

/// A total order of dictionary keys, for `keys` and `values`: numbers, then booleans,
/// characters and strings.
pub fn dict_key_order(a: &DictKey, b: &DictKey) -> std::cmp::Ordering {
    let rank = |k: &DictKey| match k {
        DictKey::Integer(i) => (0, i128::from(*i)),
        DictKey::UnsignedInteger(u) => (0, i128::from(*u)),
        DictKey::Boolean(b) => (1, i128::from(*b)),
        DictKey::Character(c) => (2, i128::from(*c)),
        DictKey::String(_) => (3, 0),
    };
    match (a, b) {
        (DictKey::String(x), DictKey::String(y)) => x.cmp(y),
        _ => rank(a).cmp(&rank(b)),
    }
}

pub fn string_list(items: Vec<Value>) -> Value {
    Value::List(Box::new(ListValue {
        items: Some(items),
        r#type: TypeValue::new(TypeBytecode::String, false),
    }))
}

/// The methods that need nothing but their receiver and arguments.
pub fn call_method(receiver: &Element, method: BuiltinMethodBytecode, args: &[Element]) -> OperationResult {
    use BuiltinMethodBytecode as M;
    let result = match method {
        M::Contains => match &receiver.value {
            Value::List(_) => {
                let needle = method_arg(args, 0, method)?;
                Value::Boolean(Some(receiver_list(receiver, method)?.0.iter().any(|v| values_equal(v, needle))))
            }
            _ => {
                let text = receiver_str(receiver, method)?;
                Value::Boolean(Some(text.contains(&text_arg(method_arg(args, 0, method)?, method)?)))
            }
        },
        M::StartsWith => {
            let text = receiver_str(receiver, method)?;
            Value::Boolean(Some(text.starts_with(&text_arg(method_arg(args, 0, method)?, method)?)))
        }
        M::EndsWith => {
            let text = receiver_str(receiver, method)?;
            Value::Boolean(Some(text.ends_with(&text_arg(method_arg(args, 0, method)?, method)?)))
        }
        M::ToUpper => Value::string(receiver_str(receiver, method)?.to_uppercase()),
        M::ToLower => Value::string(receiver_str(receiver, method)?.to_lowercase()),
        M::Trim => Value::string(receiver_str(receiver, method)?.trim()),
        M::Split => {
            let text = receiver_str(receiver, method)?;
            let separator = text_arg(method_arg(args, 0, method)?, method)?;
            let parts: Vec<Value> = if separator.is_empty() {
                text.chars().map(|c| Value::string(c.to_string())).collect()
            } else {
                text.split(separator.as_str()).map(Value::string).collect()
            };
            string_list(parts)
        }
        M::Replace => {
            let text = receiver_str(receiver, method)?;
            let from = text_arg(method_arg(args, 0, method)?, method)?;
            let to = text_arg(method_arg(args, 1, method)?, method)?;
            if from.is_empty() {
                return Err(Signal::error(
                    errors::ARGUMENT_ERROR,
                    "Method `replace` cannot replace an empty text",
                ));
            }
            Value::string(text.replace(&from, &to))
        }
        M::Substring => {
            let text = receiver_str(receiver, method)?;
            let len = text.chars().count();
            let start = char_position(method_arg(args, 0, method)?, len, method)?;
            let end = char_position(method_arg(args, 1, method)?, len, method)?;
            if start > end {
                return Err(Signal::error(
                    errors::INDEX_OUT_OF_BOUNDS_ERROR,
                    format!("Invalid range in `substring`: start {start} is after end {end}"),
                ));
            }
            Value::string(text.chars().skip(start).take(end - start).collect::<String>())
        }
        M::IndexOf => match &receiver.value {
            Value::List(_) => {
                let needle = method_arg(args, 0, method)?;
                let items = receiver_list(receiver, method)?.0;
                Value::UnsignedInteger(items.iter().position(|v| values_equal(v, needle)).map(|i| i as u64))
            }
            _ => {
                let text = receiver_str(receiver, method)?;
                let needle = text_arg(method_arg(args, 0, method)?, method)?;
                Value::UnsignedInteger(text.find(&needle).map(|byte| text[..byte].chars().count() as u64))
            }
        },
        M::Keys | M::Values => {
            let dict = receiver_dict(receiver, method)?;
            let mut entries: Vec<(&DictKey, &Value)> = dict.entries.iter().flatten().collect();
            entries.sort_by(|a, b| dict_key_order(a.0, b.0));
            let (items, r#type) = if method == M::Keys {
                let mut key_type = dict.key_type.clone();
                key_type.is_nullable = false;
                (entries.iter().map(|(k, _)| k.to_value()).collect(), key_type)
            } else {
                (entries.iter().map(|(_, v)| (*v).clone()).collect(), dict.value_type.clone())
            };
            Value::List(Box::new(ListValue { items: Some(items), r#type }))
        }
        M::HasKey => {
            let dict = receiver_dict(receiver, method)?;
            let key = method_arg(args, 0, method)?;
            let found = crate::operations::convert(key, &dict.key_type, true)
                .ok()
                .and_then(|k| DictKey::from_value(&k.value).ok())
                .is_some_and(|k| dict.entries.as_ref().is_some_and(|e| e.contains_key(&k)));
            Value::Boolean(Some(found))
        }
        // A null receiver is written `null`, like a null attribute.
        M::Serialize => Value::string(crate::operations::serialize(&receiver.value)?),
        M::Deserialize => match &receiver.value {
            Value::String(Some(text)) => crate::operations::deserialize(text)?,
            Value::Null | Value::String(None) => return Err(Signal::null_method_error(method.source_name())),
            _ => return Err(wrong_receiver(receiver, method)),
        },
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
        M::Repeat => {
            let text = receiver_str(receiver, method)?;
            let count = count_arg(method_arg(args, 0, method)?, method)?;
            if text.len().saturating_mul(count) > MAX_TEXT_BYTES {
                return Err(too_long(method));
            }
            Value::string(text.repeat(count))
        }
        M::PadLeft | M::PadRight => {
            let text = receiver_str(receiver, method)?;
            let width = count_arg(method_arg(args, 0, method)?, method)?;
            let fill = text_arg(method_arg(args, 1, method)?, method)?;
            let mut fill_chars = fill.chars();
            let (Some(fill), None) = (fill_chars.next(), fill_chars.next()) else {
                return Err(Signal::error(
                    errors::ARGUMENT_ERROR,
                    format!("Method `{}` fills with a single character", method.source_name()),
                ));
            };
            let missing = width.saturating_sub(text.chars().count());
            if text.len().saturating_add(missing.saturating_mul(fill.len_utf8())) > MAX_TEXT_BYTES {
                return Err(too_long(method));
            }
            let padding: String = std::iter::repeat_n(fill, missing).collect();
            Value::string(if method == M::PadLeft { padding + text } else { format!("{text}{padding}") })
        }
        M::CharAt => {
            let text = receiver_str(receiver, method)?;
            let len = text.chars().count();
            let index = char_position(method_arg(args, 0, method)?, len, method)?;
            match text.chars().nth(index) {
                Some(c) => Value::Character(Some(c as u32)),
                None => {
                    return Err(Signal::error(
                        errors::INDEX_OUT_OF_BOUNDS_ERROR,
                        format!("Index {index} out of bounds in `charAt`"),
                    ));
                }
            }
        }
        M::Chars => {
            let text = receiver_str(receiver, method)?;
            Value::List(Box::new(ListValue {
                items: Some(text.chars().map(|c| Value::Character(Some(c as u32))).collect()),
                r#type: TypeValue::new(TypeBytecode::Char, false),
            }))
        }
        M::Count => match &receiver.value {
            Value::List(_) => {
                let needle = method_arg(args, 0, method)?;
                let items = receiver_list(receiver, method)?.0;
                Value::UnsignedInteger(Some(items.iter().filter(|v| values_equal(v, needle)).count() as u64))
            }
            _ => {
                let text = receiver_str(receiver, method)?;
                let needle = text_arg(method_arg(args, 0, method)?, method)?;
                if needle.is_empty() {
                    return Err(Signal::error(errors::ARGUMENT_ERROR, "Method `count` cannot count an empty text"));
                }
                Value::UnsignedInteger(Some(text.matches(needle.as_str()).count() as u64))
            }
        },
        M::LastIndexOf => match &receiver.value {
            Value::List(_) => {
                let needle = method_arg(args, 0, method)?;
                let items = receiver_list(receiver, method)?.0;
                Value::UnsignedInteger(items.iter().rposition(|v| values_equal(v, needle)).map(|i| i as u64))
            }
            _ => {
                let text = receiver_str(receiver, method)?;
                let needle = text_arg(method_arg(args, 0, method)?, method)?;
                Value::UnsignedInteger(text.rfind(&needle).map(|byte| text[..byte].chars().count() as u64))
            }
        },
        M::IsDigit | M::IsAlpha | M::IsWhitespace => {
            let test = |c: char| match method {
                M::IsDigit => c.is_ascii_digit(),
                M::IsAlpha => c.is_alphabetic(),
                _ => c.is_whitespace(),
            };
            let matches = match &receiver.value {
                Value::Character(Some(c)) => char::from_u32(*c).is_some_and(test),
                // Every character, and at least one.
                Value::String(Some(s)) => !s.is_empty() && s.chars().all(test),
                Value::Null | Value::Character(None) | Value::String(None) => {
                    return Err(Signal::null_method_error(method.source_name()));
                }
                _ => return Err(wrong_receiver(receiver, method)),
            };
            Value::Boolean(Some(matches))
        }
        M::TrimStart => Value::string(receiver_str(receiver, method)?.trim_start()),
        M::TrimEnd => Value::string(receiver_str(receiver, method)?.trim_end()),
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
                        crate::operations::methods::compare_values(item, item)?;
                    }
                    let mut best: Option<&Value> = None;
                    for item in items {
                        let better = match best {
                            None => true,
                            Some(current) => {
                                let order = crate::operations::methods::compare_values(item, current)?;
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
        M::ToInt => Value::Integer(parse_int(receiver_str(receiver, method)?)),
        M::ToUint => Value::UnsignedInteger(parse_uint(receiver_str(receiver, method)?)),
        M::ToFloat => Value::Float(parse_float(receiver_str(receiver, method)?)),
        M::Get => {
            let dict = receiver_dict(receiver, method)?;
            let key = method_arg(args, 0, method)?;
            let default = method_arg(args, 1, method)?;
            let found = crate::operations::convert(key, &dict.key_type, true)
                .ok()
                .and_then(|k| DictKey::from_value(&k.value).ok())
                .and_then(|k| dict.entries.as_ref().and_then(|e| e.get(&k)).cloned());
            match found {
                Some(value) => value,
                None => crate::operations::convert(default, &dict.value_type, true)
                    .map_err(|_| {
                        Signal::error(
                            errors::TYPE_ERROR,
                            format!(
                                "Default of `get` must be {}",
                                crate::operations::repr_type(&dict.value_type)
                            ),
                        )
                    })?
                    .value,
            }
        }
        _ => return eval_receiver_method(receiver, method),
    };
    Ok(Element::init(result))
}

/// Longest text `repeat`, `padLeft`, `padRight` and `join` make: 16 MiB.
const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;

fn too_long(method: BuiltinMethodBytecode) -> Signal {
    Signal::error(
        errors::ARGUMENT_ERROR,
        format!("Method `{}` would make a text longer than 16 MiB", method.source_name()),
    )
}

fn checked_text(text: String, method: BuiltinMethodBytecode) -> Result<Value, Signal> {
    if text.len() > MAX_TEXT_BYTES {
        return Err(too_long(method));
    }
    Ok(Value::string(text))
}

/// A count or a width: an `int` or a `uint`, not negative.
fn count_arg(arg: &Element, method: BuiltinMethodBytecode) -> Result<usize, Signal> {
    match arg.value {
        Value::UnsignedInteger(Some(u)) => Ok(usize::try_from(u).unwrap_or(usize::MAX)),
        Value::Integer(Some(i)) if i >= 0 => Ok(usize::try_from(i).unwrap_or(usize::MAX)),
        Value::Integer(Some(i)) => Err(Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Method `{}` cannot take a negative count ({i})", method.source_name()),
        )),
        Value::Null | Value::Integer(None) | Value::UnsignedInteger(None) => {
            Err(Signal::null_operation_error(method.source_name()))
        }
        _ => Err(Signal::error(errors::TYPE_ERROR, format!("Method `{}` expects an <int> or a <uint>", method.source_name()))),
    }
}

/// The methods without arguments of the first bytecode versions.
pub fn eval_receiver_method(receiver: &Element, method: BuiltinMethodBytecode) -> OperationResult {
    use BuiltinMethodBytecode as M;
    match method {
        M::Length => match &receiver.value {
            Value::String(Some(s)) => Ok(Element::init(Value::UnsignedInteger(Some(
                s.chars().count() as u64,
            )))),
            Value::List(l) => {
                let len = l
                    .items
                    .as_ref()
                    .ok_or_else(|| Signal::null_method_error("length"))?
                    .len();
                Ok(Element::init(Value::UnsignedInteger(Some(len as u64))))
            }
            Value::Dict(d) => {
                let len = d
                    .entries
                    .as_ref()
                    .ok_or_else(|| Signal::null_method_error("length"))?
                    .len();
                Ok(Element::init(Value::UnsignedInteger(Some(len as u64))))
            }
            Value::Null | Value::String(None) => Err(Signal::null_method_error("length")),
            _ => Err(Signal::error(
                errors::METHOD_ERROR,
                "Method `length` is only available on string, list, or dict",
            )),
        },
        M::IsEmpty => match &receiver.value {
            Value::String(Some(s)) => Ok(Element::init(Value::Boolean(Some(s.is_empty())))),
            Value::List(l) => {
                let empty = l
                    .items
                    .as_ref()
                    .ok_or_else(|| Signal::null_method_error("isEmpty"))?
                    .is_empty();
                Ok(Element::init(Value::Boolean(Some(empty))))
            }
            Value::Dict(d) => {
                let empty = d
                    .entries
                    .as_ref()
                    .ok_or_else(|| Signal::null_method_error("isEmpty"))?
                    .is_empty();
                Ok(Element::init(Value::Boolean(Some(empty))))
            }
            Value::Null | Value::String(None) => Err(Signal::null_method_error("isEmpty")),
            _ => Err(Signal::error(
                errors::METHOD_ERROR,
                "Method `isEmpty` is only available on string, list, or dict",
            )),
        },
        M::BinaryRepresentation => match &receiver.value {
            Value::Integer(Some(v)) => {
                Ok(Element::init(Value::string(format!("0b{:b}", *v as u64))))
            }
            Value::UnsignedInteger(Some(v)) => {
                Ok(Element::init(Value::string(format!("0b{v:b}"))))
            }
            Value::Character(Some(v)) => Ok(Element::init(Value::string(format!("0b{v:b}")))),
            Value::Null
            | Value::Integer(None)
            | Value::UnsignedInteger(None)
            | Value::Character(None) => Err(Signal::null_method_error("binRepr")),
            _ => Err(Signal::error(
                errors::METHOD_ERROR,
                "`binRepr` requires an integer or char",
            )),
        },
        M::OctalRepresentation => match &receiver.value {
            Value::Integer(Some(v)) => {
                Ok(Element::init(Value::string(format!("0o{:o}", *v as u64))))
            }
            Value::UnsignedInteger(Some(v)) => {
                Ok(Element::init(Value::string(format!("0o{v:o}"))))
            }
            Value::Character(Some(v)) => Ok(Element::init(Value::string(format!("0o{v:o}")))),
            Value::Null
            | Value::Integer(None)
            | Value::UnsignedInteger(None)
            | Value::Character(None) => Err(Signal::null_method_error("octRepr")),
            _ => Err(Signal::error(
                errors::METHOD_ERROR,
                "`octRepr` requires an integer or char",
            )),
        },
        M::HexadecimalRepresentation => match &receiver.value {
            Value::Integer(Some(v)) => {
                Ok(Element::init(Value::string(format!("0x{:x}", *v as u64))))
            }
            Value::UnsignedInteger(Some(v)) => {
                Ok(Element::init(Value::string(format!("0x{v:x}"))))
            }
            Value::Character(Some(v)) => Ok(Element::init(Value::string(format!("0x{v:x}")))),
            Value::Null
            | Value::Integer(None)
            | Value::UnsignedInteger(None)
            | Value::Character(None) => Err(Signal::null_method_error("hexRepr")),
            _ => Err(Signal::error(
                errors::METHOD_ERROR,
                "`hexRepr` requires an integer or char",
            )),
        },
        M::Name => match &receiver.value {
            Value::Error(e) => Ok(Element::init(Value::String(
                e.name.as_deref().map(Into::into),
            ))),
            Value::Null => Err(Signal::null_method_error("name")),
            _ => Err(Signal::error(
                errors::METHOD_ERROR,
                "`name` requires an error value"
            )),
        },
        M::Details => match &receiver.value {
            Value::Error(e) => Ok(Element::init(Value::String(
                e.details.as_deref().map(Into::into),
            ))),
            Value::Null => Err(Signal::null_method_error("details")),
            _ => Err(Signal::error(
                errors::METHOD_ERROR,
                "`details` requires an error value",
            )),
        },
        M::StackTrace => match &receiver.value {
            Value::Error(e) => {
                let items = e
                    .stack_trace
                    .iter()
                    .map(|s| Value::string(s.as_str()))
                    .collect();
                Ok(Element::init(Value::List(Box::new(ListValue {
                    items: Some(items),
                    r#type: TypeValue::new(TypeBytecode::String, false),
                }))))
            }
            Value::Null => Err(Signal::null_method_error("stackTrace")),
            _ => Err(Signal::error(
                errors::METHOD_ERROR,
                "`stackTrace` requires an error value",
            )),
        },
        // Methods modifying their receiver run on a place (`BuiltinMethodCallOnPlace`).
        M::Push | M::Pop | M::Insert | M::RemoveAt | M::Remove | M::Clear | M::Reverse | M::Sort
        | M::Shuffle | M::Extend | M::Fill | M::Merge => Err(Signal::error(
            errors::METHOD_ERROR,
            format!("Method `{}` modifies its receiver: call it on a variable", method.source_name()),
        )),
        // Run by the virtual machine, which calls the function they take.
        M::Map | M::Filter | M::Find | M::Any | M::All | M::SortBy | M::Reduce | M::Zip | M::GroupBy => Err(Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Method `{}` takes a function", method.source_name()),
        )),
        // Handled by `call_method` and `eval_builtin_method`.
        M::Contains | M::StartsWith | M::EndsWith | M::ToUpper | M::ToLower | M::Trim | M::Split
        | M::Replace | M::Substring | M::IndexOf | M::RandomChoice | M::Keys | M::Values
        | M::HasKey | M::Serialize | M::Deserialize | M::Join | M::Repeat | M::PadLeft
        | M::PadRight | M::CharAt | M::Chars | M::Count | M::LastIndexOf | M::IsDigit | M::IsAlpha
        | M::IsWhitespace | M::TrimStart | M::TrimEnd | M::Slice | M::First | M::Last | M::Sum
        | M::Min | M::Max | M::Get | M::Distinct | M::ToInt | M::ToUint | M::ToFloat => {
            call_method(receiver, method, &[])
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::repr;

    fn ints(values: &[i64]) -> Vec<Value> {
        values.iter().map(|v| Value::Integer(Some(*v))).collect()
    }

    fn list(items: Vec<Value>, kind: TypeBytecode) -> Element {
        Element::init(Value::List(Box::new(ListValue { items: Some(items), r#type: TypeValue::new(kind, true) })))
    }

    fn distinct(list: &Element) -> String {
        repr(&call_method(list, BuiltinMethodBytecode::Distinct, &[]).unwrap())
    }

    #[test]
    fn distinct_keeps_the_first_of_the_equal_elements() {
        assert_eq!(distinct(&list(ints(&[3, 1, 3, 2, 1]), TypeBytecode::Int)), "[3, 1, 2]");
        let floats = [0.5, 1.0, 0.5].map(|v| Value::Float(Some(v))).to_vec();
        assert_eq!(distinct(&list(floats, TypeBytecode::Float)), "[0.5, 1.0]");
        let nulls = vec![Value::Integer(None), Value::Integer(Some(1)), Value::Integer(None)];
        assert_eq!(distinct(&list(nulls, TypeBytecode::Int)), "[null, 1]");
        let mixed = vec![Value::Integer(Some(1)), Value::UnsignedInteger(Some(1)), Value::string("1")];
        assert_eq!(distinct(&list(mixed, TypeBytecode::Any)), "[1, 1]");
    }

    #[test]
    fn groups_keep_the_order_of_the_list() {
        let int = TypeValue::new(TypeBytecode::Int, false);
        let keys = ["a", "b", "a"].map(Value::string).to_vec();
        let text = TypeValue::new(TypeBytecode::String, false);
        let Ok(Value::Dict(groups)) = group_by_keys(ints(&[1, 2, 3]), keys, int.clone(), text) else {
            panic!("expected a dict");
        };
        let entries = groups.entries.unwrap();
        assert_eq!(crate::operations::repr_value(&entries[&DictKey::String("a".into())]), "[1, 3]");
        assert_eq!(entries.len(), 2);
        assert!(group_by_keys(ints(&[1]), vec![Value::Null], int.clone(), int).is_err());
    }
}
