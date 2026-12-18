//! The methods of the texts and of the characters.

use crate::bytecodes::{BuiltinMethodBytecode, TypeBytecode};
use crate::constants::errors;
use crate::operations::builtins::functions::{parse_float, parse_int, parse_uint};
use crate::results::{Element, Signal};
use crate::values::{ListValue, TypeValue, Value};
use super::{method_arg, wrong_receiver};

pub(super) fn receiver_str(receiver: &Element, method: BuiltinMethodBytecode) -> Result<&str, Signal> {
    match &receiver.value {
        Value::String(Some(s)) => Ok(s),
        _ => Err(wrong_receiver(receiver, method)),
    }
}

/// A `string` or `char` argument of a string method.
pub(super) fn text_arg(el: &Element, method: BuiltinMethodBytecode) -> Result<String, Signal> {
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
pub(super) fn char_position(arg: &Element, len: usize, method: BuiltinMethodBytecode) -> Result<usize, Signal> {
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

pub fn string_list(items: Vec<Value>) -> Value {
    Value::List(Box::new(ListValue {
        items: Some(items),
        r#type: TypeValue::new(TypeBytecode::String, false),
    }))
}

/// The methods of the texts and of the characters.
pub(super) fn text_method(receiver: &Element, method: BuiltinMethodBytecode, args: &[Element]) -> Result<Value, Signal> {
    use BuiltinMethodBytecode as M;
    Ok(match method {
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
        M::ToInt => Value::Integer(parse_int(receiver_str(receiver, method)?)),
        M::ToUint => Value::UnsignedInteger(parse_uint(receiver_str(receiver, method)?)),
        M::ToFloat => Value::Float(parse_float(receiver_str(receiver, method)?)),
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
        _ => unreachable!("routed by the caller"),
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

pub(super) fn checked_text(text: String, method: BuiltinMethodBytecode) -> Result<Value, Signal> {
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
