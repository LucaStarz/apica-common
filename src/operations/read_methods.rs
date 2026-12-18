//! The builtin methods that read their receiver: the virtual machine runs them, and the compiler
//! computes the calls on known values.

use std::collections::{HashMap, HashSet};

use crate::bytecodes::{BuiltinMethodBytecode, TypeBytecode};
use crate::constants::errors;
use crate::operations::common::equals_value;
use crate::operations::functions::{parse_float, parse_int, parse_uint};
use crate::results::{Element, OperationResult, Signal};
use crate::values::dict_value::{DictKey, DictValue};
use crate::operations::convert;
use crate::values::{ListValue, SetValue, TypeValue, Value};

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
            Value::Set(set) => {
                let items = set.items.as_ref().ok_or_else(|| Signal::null_method_error(method.source_name()))?;
                // A value the set cannot hold is not in it.
                let needle = convert(method_arg(args, 0, method)?, &set.r#type, true).ok();
                let found = needle.and_then(|n| DictKey::from_value(&n.value).ok()).is_some_and(|key| items.contains(&key));
                Value::Boolean(Some(found))
            }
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
        M::Reversed => match &receiver.value {
            Value::List(_) => {
                let (items, r#type) = receiver_list(receiver, method)?;
                list_value(items.iter().rev().cloned().collect(), r#type)
            }
            _ => Value::string(receiver_str(receiver, method)?.chars().rev().collect::<String>()),
        },
        M::Sorted => {
            let (items, r#type) = receiver_list(receiver, method)?;
            let mut copy = list_value(items.clone(), r#type);
            crate::operations::methods::call_on_place(&mut copy, M::Sort, &[])?;
            copy
        }
        M::Union | M::Intersect | M::Except | M::IsSubsetOf if matches!(receiver.value, Value::Set(_)) => {
            set_operation(receiver, method, method_arg(args, 0, method)?)?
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
        M::Capitalize => {
            let text = receiver_str(receiver, method)?;
            let mut chars = text.chars();
            Value::string(match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
                None => String::new(),
            })
        }
        M::ToTitleCase => {
            let text = receiver_str(receiver, method)?;
            let mut title = String::with_capacity(text.len());
            let mut starts_word = true;
            for c in text.chars() {
                if c.is_alphanumeric() {
                    if starts_word {
                        title.extend(c.to_uppercase());
                    } else {
                        title.extend(c.to_lowercase());
                    }
                    starts_word = false;
                } else {
                    title.push(c);
                    // `l'eau` and `don't` keep a lower letter after the apostrophe.
                    starts_word = c != '\'' && c != '’';
                }
            }
            Value::string(title)
        }
        M::Lines => {
            let text = receiver_str(receiver, method)?;
            string_list(text.lines().map(Value::string).collect())
        }
        M::Words => {
            let text = receiver_str(receiver, method)?;
            string_list(text.split_whitespace().map(Value::string).collect())
        }
        M::RemovePrefix | M::RemoveSuffix => {
            let text = receiver_str(receiver, method)?;
            let part = text_arg(method_arg(args, 0, method)?, method)?;
            let rest = if method == M::RemovePrefix { text.strip_prefix(part.as_str()) } else { text.strip_suffix(part.as_str()) };
            Value::string(rest.unwrap_or(text))
        }
        M::ReplaceFirst => {
            let text = receiver_str(receiver, method)?;
            let from = text_arg(method_arg(args, 0, method)?, method)?;
            let to = text_arg(method_arg(args, 1, method)?, method)?;
            if from.is_empty() {
                return Err(Signal::error(
                    errors::ARGUMENT_ERROR,
                    "Method `replaceFirst` cannot replace an empty text",
                ));
            }
            Value::string(text.replacen(&from, &to, 1))
        }
        M::IsAlphanumeric | M::IsUpper | M::IsLower => {
            let test = |c: char| match method {
                M::IsAlphanumeric => c.is_alphanumeric(),
                M::IsUpper => c.is_uppercase(),
                _ => c.is_lowercase(),
            };
            let matches = match &receiver.value {
                Value::Character(Some(c)) => char::from_u32(*c).is_some_and(test),
                // `isUpper` and `isLower` look at the letters only: `"A1!"` is upper.
                Value::String(Some(s)) if method == M::IsAlphanumeric => !s.is_empty() && s.chars().all(test),
                Value::String(Some(s)) => {
                    s.chars().any(char::is_alphabetic) && s.chars().filter(|c| c.is_alphabetic()).all(test)
                }
                Value::Null | Value::Character(None) | Value::String(None) => {
                    return Err(Signal::null_method_error(method.source_name()));
                }
                _ => return Err(wrong_receiver(receiver, method)),
            };
            Value::Boolean(Some(matches))
        }
        M::EqualsIgnoreCase => {
            let text = receiver_str(receiver, method)?;
            let other = text_arg(method_arg(args, 0, method)?, method)?;
            Value::Boolean(Some(text.to_lowercase() == other.to_lowercase()))
        }
        M::Compare => {
            let text = receiver_str(receiver, method)?;
            let other = text_arg(method_arg(args, 0, method)?, method)?;
            Value::Integer(Some(match compare_texts(text, &other) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            }))
        }
        M::CodePoint => match receiver.value {
            Value::Character(Some(c)) => Value::UnsignedInteger(Some(u64::from(c))),
            Value::Null | Value::Character(None) => return Err(Signal::null_method_error(method.source_name())),
            _ => return Err(wrong_receiver(receiver, method)),
        },
        M::Truncate => {
            let text = receiver_str(receiver, method)?;
            let length = count_arg(method_arg(args, 0, method)?, method)?;
            Value::string(text.chars().take(length).collect::<String>())
        }
        M::Center => {
            let text = receiver_str(receiver, method)?;
            let width = count_arg(method_arg(args, 0, method)?, method)?;
            let fill = single_char(&text_arg(method_arg(args, 1, method)?, method)?, method)?;
            let missing = width.saturating_sub(text.chars().count());
            if text.len().saturating_add(missing.saturating_mul(fill.len_utf8())) > MAX_TEXT_BYTES {
                return Err(too_long(method));
            }
            // The extra character of an odd count goes to the right.
            let left: String = std::iter::repeat_n(fill, missing / 2).collect();
            let right: String = std::iter::repeat_n(fill, missing - missing / 2).collect();
            Value::string(format!("{left}{text}{right}"))
        }
        M::Matches | M::FindAll => {
            let text = receiver_str(receiver, method)?;
            let pattern = text_arg(method_arg(args, 0, method)?, method)?;
            let regex = compile_pattern(&pattern, method == M::Matches, method)?;
            if method == M::Matches {
                Value::Boolean(Some(regex.is_match(text)))
            } else {
                string_list(regex.find_iter(text).map(|m| Value::string(m.as_str())).collect())
            }
        }
        M::Next | M::Previous => {
            let member = match receiver.value {
                Value::UnsignedInteger(Some(u)) => u,
                Value::Null | Value::UnsignedInteger(None) => return Err(Signal::null_method_error(method.source_name())),
                _ => return Err(wrong_receiver(receiver, method)),
            };
            let members = match &method_arg(args, 0, method)?.value {
                Value::List(list) => list.items.as_deref().unwrap_or_default(),
                _ => &[],
            };
            let Some(index) = members.iter().position(|m| matches!(m, Value::UnsignedInteger(Some(u)) if *u == member)) else {
                return Err(Signal::error(
                    errors::ARGUMENT_ERROR,
                    format!("{member} is not a member of the enumeration in `{}`", method.source_name()),
                ));
            };
            // Goes round: the member after the last one is the first one.
            let next = if method == M::Next { (index + 1) % members.len() } else { (index + members.len() - 1) % members.len() };
            members[next].clone()
        }
        _ => return eval_receiver_method(receiver, method),
    };
    Ok(Element::init(result))
}

fn list_value(items: Vec<Value>, r#type: &TypeValue) -> Value {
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

fn single_char(fill: &str, method: BuiltinMethodBytecode) -> Result<char, Signal> {
    let mut chars = fill.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Ok(c),
        _ => Err(Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Method `{}` fills with a single character", method.source_name()),
        )),
    }
}

/// Longest pattern `matches` and `findAll` take, and size of the automaton they build.
const MAX_PATTERN_BYTES: usize = 4096;
const MAX_REGEX_SIZE: usize = 1 << 20;

/// The regular expression `pattern`; `whole` makes it match the whole text.
fn compile_pattern(pattern: &str, whole: bool, method: BuiltinMethodBytecode) -> Result<regex::Regex, Signal> {
    let invalid = |reason: String| {
        Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Invalid pattern in `{}`: {reason}", method.source_name()),
        )
    };
    if pattern.len() > MAX_PATTERN_BYTES {
        return Err(invalid("longer than 4096 bytes".to_string()));
    }
    let source = if whole { format!("^(?:{pattern})$") } else { pattern.to_string() };
    regex::RegexBuilder::new(&source)
        .size_limit(MAX_REGEX_SIZE)
        .dfa_size_limit(MAX_REGEX_SIZE)
        .build()
        .map_err(|e| invalid(e.to_string().lines().last().unwrap_or_default().trim().to_string()))
}

/// The letter without its accent, for `compare`: `é` is `e`, `Ç` is `C`.
fn without_accent(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
        'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' | 'Ā' | 'Ă' | 'Ą' => 'A',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'Ç' | 'Ć' | 'Ĉ' | 'Ċ' | 'Č' => 'C',
        'ď' | 'đ' => 'd',
        'Ď' | 'Đ' => 'D',
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
        'È' | 'É' | 'Ê' | 'Ë' | 'Ē' | 'Ĕ' | 'Ė' | 'Ę' | 'Ě' => 'E',
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
        'Ĝ' | 'Ğ' | 'Ġ' | 'Ģ' => 'G',
        'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
        'Ì' | 'Í' | 'Î' | 'Ï' | 'Ĩ' | 'Ī' | 'Ĭ' | 'Į' | 'İ' => 'I',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'Ñ' | 'Ń' | 'Ņ' | 'Ň' => 'N',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => 'o',
        'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' | 'Ō' | 'Ŏ' | 'Ő' => 'O',
        'ś' | 'ŝ' | 'ş' | 'š' => 's',
        'Ś' | 'Ŝ' | 'Ş' | 'Š' => 'S',
        'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
        'Ù' | 'Ú' | 'Û' | 'Ü' | 'Ũ' | 'Ū' | 'Ŭ' | 'Ů' | 'Ű' | 'Ų' => 'U',
        'ý' | 'ÿ' => 'y',
        'Ý' | 'Ÿ' => 'Y',
        'ź' | 'ż' | 'ž' => 'z',
        'Ź' | 'Ż' | 'Ž' => 'Z',
        _ => c,
    }
}

/// Alphabetical order, as a dictionary sorts words: accents and case only break ties
/// (`"eau" < "Été" < "étude"`).
pub fn compare_texts(a: &str, b: &str) -> std::cmp::Ordering {
    let key = |text: &str| -> String { text.chars().map(without_accent).flat_map(char::to_lowercase).collect() };
    key(a)
        .cmp(&key(b))
        .then_with(|| {
            let accents = |text: &str| -> String { text.chars().flat_map(char::to_lowercase).collect() };
            accents(a).cmp(&accents(b))
        })
        .then_with(|| b.cmp(a))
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
fn set_operation(receiver: &Element, method: BuiltinMethodBytecode, arg: &Element) -> Result<Value, Signal> {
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
            Value::Set(set) => {
                let len = set.items.as_ref().ok_or_else(|| Signal::null_method_error("length"))?.len();
                Ok(Element::init(Value::UnsignedInteger(Some(len as u64))))
            }
            Value::Null | Value::String(None) => Err(Signal::null_method_error("length")),
            _ => Err(Signal::error(
                errors::METHOD_ERROR,
                "Method `length` is only available on string, list, dict or set",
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
            Value::Set(set) => {
                let empty = set.items.as_ref().ok_or_else(|| Signal::null_method_error("isEmpty"))?.is_empty();
                Ok(Element::init(Value::Boolean(Some(empty))))
            }
            Value::Null | Value::String(None) => Err(Signal::null_method_error("isEmpty")),
            _ => Err(Signal::error(
                errors::METHOD_ERROR,
                "Method `isEmpty` is only available on string, list, dict or set",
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
        M::Push | M::Pop | M::Insert | M::RemoveAt | M::Remove | M::Clear | M::Reverse | M::Sort | M::Add
        | M::Shuffle | M::Extend | M::Fill | M::Merge | M::RemoveValue | M::Swap | M::RemoveRange
        | M::InsertAll | M::Resize => Err(Signal::error(
            errors::METHOD_ERROR,
            format!("Method `{}` modifies its receiver: call it on a variable", method.source_name()),
        )),
        // Run by the virtual machine, which calls the function they take.
        M::Map | M::Filter | M::Find | M::Any | M::All | M::SortBy | M::Reduce | M::Zip | M::GroupBy
        | M::FindIndex | M::FindLast | M::CountWhere | M::RemoveWhere | M::SortWith => Err(Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Method `{}` takes a function", method.source_name()),
        )),
        // Handled by `call_method` and `eval_builtin_method`.
        M::Contains | M::StartsWith | M::EndsWith | M::ToUpper | M::ToLower | M::Trim | M::Split
        | M::Replace | M::Substring | M::IndexOf | M::RandomChoice | M::Keys | M::Values
        | M::HasKey | M::Serialize | M::Deserialize | M::Join | M::Repeat | M::PadLeft
        | M::PadRight | M::CharAt | M::Chars | M::Count | M::LastIndexOf | M::IsDigit | M::IsAlpha
        | M::IsWhitespace | M::TrimStart | M::TrimEnd | M::Slice | M::First | M::Last | M::Sum
        | M::Min | M::Max | M::Get | M::Distinct | M::ToInt | M::ToUint | M::ToFloat | M::GetOr | M::Reversed
        | M::Sorted | M::Union | M::Intersect | M::Except | M::Capitalize | M::ToTitleCase | M::Lines
        | M::Words | M::RemovePrefix | M::RemoveSuffix | M::ReplaceFirst | M::IsAlphanumeric | M::IsUpper
        | M::IsLower | M::EqualsIgnoreCase | M::Compare | M::CodePoint | M::Truncate | M::Center
        | M::Matches | M::FindAll | M::Next | M::Previous | M::IsSubsetOf => call_method(receiver, method, &[]),
        M::Shuffled => Err(Signal::error(
            errors::METHOD_ERROR,
            "Method `shuffled` needs the random generator of the system",
        )),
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
    fn call(receiver: Value, method: BuiltinMethodBytecode, args: &[Value]) -> String {
        let args: Vec<Element> = args.iter().cloned().map(Element::init).collect();
        match call_method(&Element::init(receiver), method, &args) {
            Ok(result) => repr(&result),
            Err(signal) => format!("error {}", crate::operations::repr_value(&signal.value)),
        }
    }

    #[test]
    fn lists_read_since_0_14() {
        use BuiltinMethodBytecode as M;
        let l = || list(ints(&[3, 1, 2]), TypeBytecode::Int).value;
        let i = |v: i64| Value::Integer(Some(v));
        assert_eq!(call(l(), M::GetOr, &[i(1), i(0)]), "1");
        assert_eq!(call(l(), M::GetOr, &[i(-1), i(0)]), "2");
        assert_eq!(call(l(), M::GetOr, &[i(5), i(0)]), "0");
        assert_eq!(call(l(), M::GetOr, &[i(-4), i(9)]), "9");
        assert_eq!(call(l(), M::Reversed, &[]), "[2, 1, 3]");
        assert_eq!(call(l(), M::Sorted, &[]), "[1, 2, 3]");
        let other = list(ints(&[2, 5, 5]), TypeBytecode::Int).value;
        assert_eq!(call(l(), M::Union, std::slice::from_ref(&other)), "[3, 1, 2, 5]");
        assert_eq!(call(l(), M::Intersect, std::slice::from_ref(&other)), "[2]");
        assert_eq!(call(l(), M::Except, std::slice::from_ref(&other)), "[3, 1]");
    }

    #[test]
    fn texts_since_0_14() {
        use BuiltinMethodBytecode as M;
        let s = Value::string;
        let u = |v: u64| Value::UnsignedInteger(Some(v));
        assert_eq!(call(s("élan vital"), M::Capitalize, &[]), "Élan vital");
        assert_eq!(call(s("l'ÉTÉ est LÀ"), M::ToTitleCase, &[]), "L'été Est Là");
        assert_eq!(call(s("abc"), M::Reversed, &[]), "cba");
        assert_eq!(call(s("a\r\nb\n"), M::Lines, &[]), "[a, b]");
        assert_eq!(call(s("  un  deux\ttrois "), M::Words, &[]), "[un, deux, trois]");
        assert_eq!(call(s("item_12"), M::RemovePrefix, &[s("item_")]), "12");
        assert_eq!(call(s("item_12"), M::RemoveSuffix, &[s("x")]), "item_12");
        assert_eq!(call(s("a-b-c"), M::ReplaceFirst, &[s("-"), s("+")]), "a+b-c");
        assert_eq!(call(s("abc12"), M::IsAlphanumeric, &[]), "true");
        assert_eq!(call(s("AB-1"), M::IsUpper, &[]), "true");
        assert_eq!(call(s("12"), M::IsLower, &[]), "false");
        assert_eq!(call(s("Hello"), M::EqualsIgnoreCase, &[s("hELLO")]), "true");
        assert_eq!(call(s("été"), M::Compare, &[s("etude")]), "-1");
        assert_eq!(call(s("Zoé"), M::Compare, &[s("zoe")]), "1");
        assert_eq!(call(s("b"), M::Compare, &[s("b")]), "0");
        assert_eq!(call(Value::Character(Some(65)), M::CodePoint, &[]), "65");
        assert_eq!(call(s("abcdef"), M::Truncate, &[u(3)]), "abc");
        assert_eq!(call(s("ab"), M::Center, &[u(5), s("*")]), "*ab**");
        assert_eq!(call(s("2026-12-17"), M::Matches, &[s(r"\d{4}-\d\d-\d\d")]), "true");
        assert_eq!(call(s("x2026-12-17"), M::Matches, &[s(r"\d{4}-\d\d-\d\d")]), "false");
        assert_eq!(call(s("a1b22c333"), M::FindAll, &[s(r"\d+")]), "[1, 22, 333]");
        assert!(call(s("a"), M::Matches, &[s("(")]).starts_with("error"));
    }

    #[test]
    fn members_go_round() {
        use BuiltinMethodBytecode as M;
        let u = |v: u64| Value::UnsignedInteger(Some(v));
        let members = Value::List(Box::new(ListValue {
            items: Some(vec![u(0), u(4), u(9)]),
            r#type: TypeValue::new(TypeBytecode::UnsignedInt, false),
        }));
        assert_eq!(call(u(4), M::Next, std::slice::from_ref(&members)), "9");
        assert_eq!(call(u(9), M::Next, std::slice::from_ref(&members)), "0");
        assert_eq!(call(u(0), M::Previous, std::slice::from_ref(&members)), "9");
        assert!(call(u(5), M::Next, &[members]).starts_with("error"));
    }
}
