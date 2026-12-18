//! The builtin functions on texts and data whose result only depends on their arguments: colours
//! written as text, paths, JSON, CSV, Base64, compression and hashes.

mod encoding;
mod json;

use std::fmt::Write as _;
use crate::bytecodes::{BuiltinFunctionBytecode, TypeBytecode};
use crate::constants::errors;
use crate::operations::builtins::functions::{arg, extract_color, extract_str, extract_u64};
use crate::results::{Element, OperationResult, Signal};
use crate::values::{ListValue, TypeValue, Value};
use encoding::parse_csv;
use json::{JsonParser, write_json};

pub use encoding::{decode_base64, encode_base64, sha256};

/// Longest text these functions make or read: 16 MiB.
const MAX_BYTES: usize = 16 * 1024 * 1024;

fn invalid(func_name: &str, reason: impl std::fmt::Display) -> Signal {
    Signal::error(errors::ARGUMENT_ERROR, format!("Invalid argument in `APICA::{func_name}`: {reason}"))
}

fn text(value: impl Into<crate::values::Text>) -> OperationResult {
    Ok(Element::init(Value::String(Some(value.into()))))
}

fn checked_text(value: String, func_name: &str) -> OperationResult {
    if value.len() > MAX_BYTES {
        return Err(invalid(func_name, "the result would be longer than 16 MiB"));
    }
    text(value)
}

fn string_list(items: Vec<Value>) -> Value {
    Value::List(Box::new(ListValue { items: Some(items), r#type: TypeValue::new(TypeBytecode::String, false) }))
}

/// Runs one of the functions of this module.
pub fn call(bytecode: BuiltinFunctionBytecode, args: &[Element]) -> OperationResult {
    use BuiltinFunctionBytecode as B;
    let name = format!("{bytecode:?}");
    let name = name.as_str();
    let string = |index: usize| -> Result<&str, Signal> { extract_str(arg(args, index, name)?, name) };
    match bytecode {
        B::ParseColor => Ok(Element::init(Value::UnsignedInteger(parse_color(string(0)?)))),
        B::ColorToHex => {
            let (r, g, b, a) = extract_color(arg(args, 0, name)?, name)?;
            text(if a == 0xFF { format!("#{r:02X}{g:02X}{b:02X}") } else { format!("#{r:02X}{g:02X}{b:02X}{a:02X}") })
        }
        B::JoinPath => {
            let mut parts = Vec::with_capacity(args.len());
            for (index, part) in args.iter().enumerate() {
                let part = extract_str(part, name).map_err(|_| invalid(name, format!("part {} is not a string", index + 1)))?;
                parts.push(part);
            }
            checked_text(join_path(&parts), name)
        }
        B::GetFileName => text(file_name(string(0)?)),
        B::GetFileExtension => {
            let file = file_name(string(0)?);
            // `.hidden` has no extension.
            text(match file.rfind('.') {
                Some(dot) if dot > 0 => &file[dot + 1..],
                _ => "",
            })
        }
        B::GetParentPath => {
            let path = string(0)?.trim_end_matches('/');
            text(match path.rfind('/') {
                Some(slash) => &path[..slash],
                None => "",
            })
        }
        B::ParseJSON => {
            let source = string(0)?;
            let mut parser = JsonParser { bytes: source.as_bytes(), at: 0, depth: 0 };
            let value = parser.document().map_err(|reason| {
                Signal::error(errors::SERIALIZATION_ERROR, format!("Invalid JSON in `APICA::ParseJSON`: {reason}"))
            })?;
            Ok(Element::init(value))
        }
        B::ToJSON => {
            let mut out = String::new();
            write_json(&arg(args, 0, name)?.value, &mut out, 0)?;
            checked_text(out, name)
        }
        B::ParseCSV => {
            let separator = string(1)?;
            let mut chars = separator.chars();
            let (Some(separator), None) = (chars.next(), chars.next()) else {
                return Err(invalid(name, "the separator must be a single character"));
            };
            let rows = parse_csv(string(0)?, separator)
                .into_iter()
                .map(|row| string_list(row.into_iter().map(Value::string).collect()))
                .collect();
            let row_type = TypeValue::with_contained(TypeBytecode::List, false, vec![TypeValue::new(TypeBytecode::String, false)]);
            Ok(Element::init(Value::List(Box::new(ListValue { items: Some(rows), r#type: row_type }))))
        }
        B::Compress => {
            let compressed = miniz_oxide::deflate::compress_to_vec(string(0)?.as_bytes(), 6);
            checked_text(encode_base64(&compressed), name)
        }
        B::Decompress => {
            let decompressed = decode_base64(string(0)?).and_then(|bytes| {
                miniz_oxide::inflate::decompress_to_vec_with_limit(&bytes, MAX_BYTES).ok()
            });
            Ok(Element::init(Value::String(decompressed.and_then(|bytes| String::from_utf8(bytes).ok()).map(Into::into))))
        }
        B::EncodeBase64 => checked_text(encode_base64(string(0)?.as_bytes()), name),
        B::DecodeBase64 => {
            let decoded = decode_base64(string(0)?).and_then(|bytes| String::from_utf8(bytes).ok());
            Ok(Element::init(Value::String(decoded.map(Into::into))))
        }
        B::HashText => {
            let digest = sha256(string(0)?.as_bytes());
            let mut hex = String::with_capacity(64);
            for byte in digest {
                let _ = write!(hex, "{byte:02x}");
            }
            text(hex)
        }
        B::FromCodePoint => {
            let code = extract_u64(arg(args, 0, name)?, name)?;
            let c = u32::try_from(code).ok().and_then(char::from_u32);
            Ok(Element::init(Value::Character(c.map(|c| c as u32))))
        }
        _ => Err(Signal::error(errors::ARGUMENT_ERROR, format!("`APICA::{name}` is not a data function"))),
    }
}

/// `#RGB`, `#RGBA`, `#RRGGBB` or `#RRGGBBAA` (the `#` is optional), as `0xAARRGGBB`.
pub fn parse_color(text: &str) -> Option<u64> {
    let digits = text.trim().strip_prefix('#').unwrap_or(text.trim());
    if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let value = |range: std::ops::Range<usize>| u64::from_str_radix(&digits[range], 16).ok();
    let short = |index: usize| value(index..index + 1).map(|v| v * 0x11);
    let (r, g, b, a) = match digits.len() {
        3 => (short(0)?, short(1)?, short(2)?, 0xFF),
        4 => (short(0)?, short(1)?, short(2)?, short(3)?),
        6 => (value(0..2)?, value(2..4)?, value(4..6)?, 0xFF),
        8 => (value(0..2)?, value(2..4)?, value(4..6)?, value(6..8)?),
        _ => return None,
    };
    Some(a << 24 | r << 16 | g << 8 | b)
}

/// The parts joined by `/`, without doubling the slashes between them.
fn join_path(parts: &[&str]) -> String {
    let mut path = String::new();
    for part in parts.iter().filter(|part| !part.is_empty()) {
        if path.is_empty() {
            path.push_str(part);
        } else {
            path.truncate(path.trim_end_matches('/').len());
            path.push('/');
            path.push_str(part.trim_start_matches('/'));
        }
    }
    path
}

fn file_name(path: &str) -> &str {
    let path = path.trim_end_matches('/');
    path.rsplit('/').next().unwrap_or(path)
}

#[cfg(test)]
mod tests;
