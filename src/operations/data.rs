//! The builtin functions on texts and data whose result only depends on their arguments: colours
//! written as text, paths, JSON, CSV, Base64, compression and hashes.

use std::collections::HashMap;
use std::fmt::Write as _;

use crate::bytecodes::{BuiltinFunctionBytecode, TypeBytecode};
use crate::constants::errors;
use crate::operations::functions::{arg, extract_color, extract_str, extract_u64};
use crate::results::{Element, OperationResult, Signal};
use crate::values::dict_value::{DictKey, DictValue};
use crate::values::{ListValue, TypeValue, Value};

/// Longest text these functions make or read: 16 MiB.
const MAX_BYTES: usize = 16 * 1024 * 1024;
/// Deepest nesting of arrays and objects `ParseJSON` reads.
const MAX_JSON_DEPTH: usize = 128;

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

/// Rows of a CSV text: a field between quotes can hold the separator, line breaks and `""`
/// (a quote). Empty lines are left out.
fn parse_csv(source: &str, separator: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            '"' if quoted => quoted = false,
            '"' if field.is_empty() => quoted = true,
            c if c == separator && !quoted => row.push(std::mem::take(&mut field)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut field));
                if row.len() > 1 || !row[0].is_empty() {
                    rows.push(std::mem::take(&mut row));
                }
                row.clear();
            }
            c => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, &b)| n | u32::from(b) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(BASE64[(n >> (18 - 6 * i) & 0x3F) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// `None` when `text` is not Base64 (white space is ignored).
pub fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let digits: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let body = digits.strip_suffix(b"==").or_else(|| digits.strip_suffix(b"=")).unwrap_or(&digits);
    if !digits.len().is_multiple_of(4) || body.contains(&b'=') {
        return None;
    }
    let mut out = Vec::with_capacity(body.len() * 3 / 4);
    for chunk in body.chunks(4) {
        let mut n = 0u32;
        for (i, &digit) in chunk.iter().enumerate() {
            let value = BASE64.iter().position(|&b| b == digit)? as u32;
            n |= value << (18 - 6 * i);
        }
        for i in 0..chunk.len() - 1 {
            out.push((n >> (16 - 8 * i)) as u8);
        }
    }
    Some(out)
}

/// SHA-256 of `data`.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
        0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
        0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
        0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
        0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
        0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] =
        [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((data.len() as u64).wrapping_mul(8)).to_be_bytes());
    for block in message.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (state, value) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *state = state.wrapping_add(value);
        }
    }
    let mut digest = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        digest[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    digest
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    at: usize,
    depth: usize,
}

impl JsonParser<'_> {
    fn document(&mut self) -> Result<Value, String> {
        let value = self.value()?;
        self.skip_space();
        if self.at < self.bytes.len() {
            return Err(format!("unexpected text at byte {}", self.at));
        }
        Ok(value)
    }

    fn skip_space(&mut self) {
        while self.bytes.get(self.at).is_some_and(|b| b.is_ascii_whitespace()) {
            self.at += 1;
        }
    }

    fn expect(&mut self, word: &str) -> Result<(), String> {
        if self.bytes[self.at..].starts_with(word.as_bytes()) {
            self.at += word.len();
            Ok(())
        } else {
            Err(format!("expected `{word}` at byte {}", self.at))
        }
    }

    fn value(&mut self) -> Result<Value, String> {
        self.skip_space();
        match self.bytes.get(self.at) {
            None => Err("unexpected end".to_string()),
            Some(b'n') => self.expect("null").map(|()| Value::Null),
            Some(b't') => self.expect("true").map(|()| Value::Boolean(Some(true))),
            Some(b'f') => self.expect("false").map(|()| Value::Boolean(Some(false))),
            Some(b'"') => self.string().map(Value::string),
            Some(b'[') => self.nested(|parser| parser.array()),
            Some(b'{') => self.nested(|parser| parser.object()),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => Err(format!("unexpected character at byte {}", self.at)),
        }
    }

    fn nested(&mut self, read: impl FnOnce(&mut Self) -> Result<Value, String>) -> Result<Value, String> {
        self.depth += 1;
        if self.depth > MAX_JSON_DEPTH {
            return Err("nested more than 128 times".to_string());
        }
        let value = read(self);
        self.depth -= 1;
        value
    }

    fn array(&mut self) -> Result<Value, String> {
        self.at += 1;
        let mut items = Vec::new();
        self.skip_space();
        if self.bytes.get(self.at) == Some(&b']') {
            self.at += 1;
        } else {
            loop {
                items.push(self.value()?);
                self.skip_space();
                match self.bytes.get(self.at) {
                    Some(b',') => self.at += 1,
                    Some(b']') => {
                        self.at += 1;
                        break;
                    }
                    _ => return Err(format!("expected `,` or `]` at byte {}", self.at)),
                }
            }
        }
        Ok(Value::List(Box::new(ListValue { items: Some(items), r#type: TypeValue::new(TypeBytecode::Any, true) })))
    }

    fn object(&mut self) -> Result<Value, String> {
        self.at += 1;
        let mut entries = HashMap::new();
        self.skip_space();
        if self.bytes.get(self.at) == Some(&b'}') {
            self.at += 1;
        } else {
            loop {
                self.skip_space();
                if self.bytes.get(self.at) != Some(&b'"') {
                    return Err(format!("expected a key at byte {}", self.at));
                }
                let key = self.string()?;
                self.skip_space();
                self.expect(":")?;
                let value = self.value()?;
                entries.insert(DictKey::String(key.into()), value);
                self.skip_space();
                match self.bytes.get(self.at) {
                    Some(b',') => self.at += 1,
                    Some(b'}') => {
                        self.at += 1;
                        break;
                    }
                    _ => return Err(format!("expected `,` or `}}` at byte {}", self.at)),
                }
            }
        }
        Ok(Value::Dict(Box::new(DictValue {
            key_type: TypeValue::new(TypeBytecode::String, false),
            value_type: TypeValue::new(TypeBytecode::Any, true),
            entries: Some(entries),
        })))
    }

    fn string(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut out = String::new();
        loop {
            let start = self.at;
            while self.bytes.get(self.at).is_some_and(|&b| b != b'"' && b != b'\\') {
                self.at += 1;
            }
            out.push_str(std::str::from_utf8(&self.bytes[start..self.at]).map_err(|_| "invalid UTF-8")?);
            match self.bytes.get(self.at) {
                None => return Err("unterminated string".to_string()),
                Some(b'"') => {
                    self.at += 1;
                    return Ok(out);
                }
                Some(_) => {
                    self.at += 1;
                    let escaped = *self.bytes.get(self.at).ok_or("unterminated string")?;
                    self.at += 1;
                    match escaped {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let mut code = self.hex4()?;
                            // A surrogate pair.
                            if (0xD800..0xDC00).contains(&code) && self.bytes[self.at..].starts_with(b"\\u") {
                                self.at += 2;
                                let low = self.hex4()?;
                                code = 0x10000 + ((code - 0xD800) << 10) + (low.wrapping_sub(0xDC00) & 0x3FF);
                            }
                            out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                        }
                        _ => return Err(format!("invalid escape at byte {}", self.at - 1)),
                    }
                }
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let digits = self.bytes.get(self.at..self.at + 4).ok_or("unterminated escape")?;
        let digits = std::str::from_utf8(digits).map_err(|_| "invalid escape")?;
        self.at += 4;
        u32::from_str_radix(digits, 16).map_err(|_| "invalid escape".to_string())
    }

    fn number(&mut self) -> Result<Value, String> {
        let start = self.at;
        while self.bytes.get(self.at).is_some_and(|b| matches!(b, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')) {
            self.at += 1;
        }
        let digits = std::str::from_utf8(&self.bytes[start..self.at]).map_err(|_| "invalid number")?;
        if !digits.contains(['.', 'e', 'E'])
            && let Ok(integer) = digits.parse::<i64>()
        {
            return Ok(Value::Integer(Some(integer)));
        }
        digits.parse::<f64>().map(|f| Value::Float(Some(f))).map_err(|_| format!("invalid number `{digits}`"))
    }
}

fn write_json_string(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// `value` as JSON: a dict is an object (its keys written as texts), an instance an object of
/// its attributes. Functions, references, types and errors are refused.
fn write_json(value: &Value, out: &mut String, depth: usize) -> Result<(), Signal> {
    if depth > MAX_JSON_DEPTH || out.len() > MAX_BYTES {
        return Err(invalid("ToJSON", "the value is too large or nested too deeply"));
    }
    match value {
        v if v.is_null() => out.push_str("null"),
        Value::Boolean(Some(b)) => out.push_str(if *b { "true" } else { "false" }),
        Value::Integer(Some(i)) => {
            let _ = write!(out, "{i}");
        }
        Value::UnsignedInteger(Some(u)) => {
            let _ = write!(out, "{u}");
        }
        Value::Float(Some(f)) if f.is_finite() => {
            let _ = write!(out, "{f:?}");
        }
        Value::Float(Some(_)) => out.push_str("null"),
        Value::Character(Some(c)) => write_json_string(&char::from_u32(*c).unwrap_or('\u{FFFD}').to_string(), out),
        Value::String(Some(s)) => write_json_string(s, out),
        Value::List(list) => {
            out.push('[');
            for (i, item) in list.items.iter().flatten().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(item, out, depth + 1)?;
            }
            out.push(']');
        }
        // An array, in the order of the keys of a dictionary.
        Value::Set(set) => {
            out.push('[');
            for (i, item) in set.sorted_values().into_iter().flatten().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(&item, out, depth + 1)?;
            }
            out.push(']');
        }
        Value::Dict(dict) => {
            let mut entries: Vec<_> = dict.entries.iter().flatten().collect();
            entries.sort_by(|a, b| crate::operations::read_methods::dict_key_order(a.0, b.0));
            out.push('{');
            for (i, (key, item)) in entries.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let key = match key {
                    DictKey::String(s) => s.to_string(),
                    other => crate::operations::repr_value(&other.to_value()),
                };
                write_json_string(&key, out);
                out.push(':');
                write_json(item, out, depth + 1)?;
            }
            out.push('}');
        }
        Value::Struct(instance) => {
            out.push('{');
            for (i, (field, item)) in instance.fields.iter().flatten().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json_string(field, out);
                out.push(':');
                write_json(item, out, depth + 1)?;
            }
            out.push('}');
        }
        _ => {
            return Err(Signal::error(
                errors::TYPE_ERROR,
                format!("`APICA::ToJSON` cannot write {}", crate::operations::repr_value(value)),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::repr;
    use BuiltinFunctionBytecode as B;

    fn run(bytecode: BuiltinFunctionBytecode, args: &[Value]) -> String {
        let args: Vec<Element> = args.iter().cloned().map(Element::init).collect();
        match call(bytecode, &args) {
            Ok(result) => repr(&result),
            Err(signal) => format!("error {}", crate::operations::repr_value(&signal.value)),
        }
    }

    #[test]
    fn colors_as_text() {
        assert_eq!(parse_color("#FF8800"), Some(0xFFFF_8800));
        assert_eq!(parse_color("f80"), Some(0xFFFF_8800));
        assert_eq!(parse_color("#11223344"), Some(0x4411_2233));
        assert_eq!(parse_color("#12345"), None);
        assert_eq!(parse_color("#GG0000"), None);
        assert_eq!(run(B::ColorToHex, &[Value::UnsignedInteger(Some(0xFFFF_8800))]), "#FF8800");
        assert_eq!(run(B::ColorToHex, &[Value::UnsignedInteger(Some(0x80FF_8800))]), "#FF880080");
    }

    #[test]
    fn paths() {
        let s = Value::string;
        assert_eq!(run(B::JoinPath, &[s("saves/"), s("/slot1"), s("data.txt")]), "saves/slot1/data.txt");
        assert_eq!(run(B::GetFileName, &[s("a/b/c.png")]), "c.png");
        assert_eq!(run(B::GetFileExtension, &[s("a/b/c.tar.gz")]), "gz");
        assert_eq!(run(B::GetFileExtension, &[s(".hidden")]), "");
        assert_eq!(run(B::GetParentPath, &[s("a/b/c.png")]), "a/b");
        assert_eq!(run(B::GetParentPath, &[s("c.png")]), "");
    }

    #[test]
    fn json() {
        let s = Value::string;
        let parsed = run(B::ParseJSON, &[s(r#"{"name": "Apica", "levels": [1, 2.5, true, null], "nested": {"a": "é\n"}}"#)]);
        assert!(parsed.contains("Apica") && parsed.contains("[1, 2.5, true, null]"), "{parsed}");
        assert!(run(B::ParseJSON, &[s("[1, 2")]).starts_with("error"));
        assert!(run(B::ParseJSON, &[s("[1] x")]).starts_with("error"));
        let mut parser = JsonParser { bytes: br#"{"b": [1, "x\"y"], "a": 1.5}"#, at: 0, depth: 0 };
        let value = parser.document().unwrap();
        let mut out = String::new();
        write_json(&value, &mut out, 0).unwrap();
        assert_eq!(out, r#"{"a":1.5,"b":[1,"x\"y"]}"#);
        assert!(run(B::ParseJSON, &[s(&"[".repeat(200))]).starts_with("error"));
    }

    #[test]
    fn csv() {
        let s = Value::string;
        assert_eq!(run(B::ParseCSV, &[s("a,b\n\"c,d\",\"e\"\"f\"\r\n\n1,"), s(",")]), "[[a, b], [c,d, e\"f], [1, ]]");
        assert!(run(B::ParseCSV, &[s("a"), s(";;")]).starts_with("error"));
    }

    #[test]
    fn base64_compression_and_hashes() {
        assert_eq!(encode_base64(b"Apica!"), "QXBpY2Eh");
        assert_eq!(encode_base64(b"ab"), "YWI=");
        assert_eq!(decode_base64("YWI="), Some(b"ab".to_vec()));
        assert_eq!(decode_base64("YW=I"), None);
        let s = Value::string;
        let text = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa éé";
        let compressed = run(B::Compress, &[s(text)]);
        assert!(compressed.len() < text.len());
        assert_eq!(run(B::Decompress, &[s(&compressed)]), text);
        assert_eq!(run(B::Decompress, &[s("not base64!")]), "null");
        assert_eq!(
            run(B::HashText, &[s("abc")]),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(run(B::FromCodePoint, &[Value::UnsignedInteger(Some(233))]), "é");
        assert_eq!(run(B::FromCodePoint, &[Value::UnsignedInteger(Some(0xD800))]), "null");
    }
}
