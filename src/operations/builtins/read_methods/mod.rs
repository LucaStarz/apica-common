//! The builtin methods that read their receiver: the virtual machine runs them, and the compiler
//! computes the calls on known values.

mod list;
mod set;
mod text;

use crate::bytecodes::{BuiltinMethodBytecode, TypeBytecode};
use crate::constants::errors;
use crate::results::{Element, OperationResult, Signal};
use crate::values::dict_value::{DictKey, DictValue};
use crate::operations::convert;
use crate::values::{ListValue, TypeValue, Value};
use list::{list_method, list_value};
use set::set_operation;
use text::{receiver_str, text_arg, text_method};

pub use list::{group_by_keys, receiver_list};
pub use set::set_element;
pub use text::{compare_texts, string_list};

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
            crate::operations::builtins::methods::receivers(method)
        ),
    )
}

fn receiver_dict(receiver: &Element, method: BuiltinMethodBytecode) -> Result<&DictValue, Signal> {
    match &receiver.value {
        Value::Dict(dict) if dict.entries.is_some() => Ok(dict),
        Value::Dict(_) => Err(Signal::null_method_error(method.source_name())),
        _ => Err(wrong_receiver(receiver, method)),
    }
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
        M::Reversed => match &receiver.value {
            Value::List(_) => {
                let (items, r#type) = receiver_list(receiver, method)?;
                list_value(items.iter().rev().cloned().collect(), r#type)
            }
            _ => Value::string(receiver_str(receiver, method)?.chars().rev().collect::<String>()),
        },
        M::Union | M::Intersect | M::Except | M::IsSubsetOf if matches!(receiver.value, Value::Set(_)) => {
            set_operation(receiver, method, method_arg(args, 0, method)?)?
        }
        M::Join | M::Slice | M::First | M::Last | M::Min | M::Max | M::Sum | M::Distinct
        | M::GetOr | M::Sorted | M::Union | M::Intersect | M::Except => list_method(receiver, method, args)?,
        M::StartsWith | M::EndsWith | M::ToUpper | M::ToLower | M::Trim | M::Split
        | M::Replace | M::Substring | M::Repeat | M::PadLeft | M::PadRight | M::CharAt
        | M::Chars | M::IsDigit | M::IsAlpha | M::IsWhitespace | M::TrimStart | M::TrimEnd
        | M::ToInt | M::ToUint | M::ToFloat | M::Capitalize | M::ToTitleCase | M::Lines
        | M::Words | M::RemovePrefix | M::RemoveSuffix | M::ReplaceFirst | M::IsAlphanumeric
        | M::IsUpper | M::IsLower | M::EqualsIgnoreCase | M::Compare | M::CodePoint
        | M::Truncate | M::Center | M::Matches | M::FindAll => text_method(receiver, method, args)?,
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

#[cfg(test)]
mod tests;
