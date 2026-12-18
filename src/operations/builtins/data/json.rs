//! JSON texts.

use std::collections::HashMap;
use std::fmt::Write as _;
use crate::bytecodes::TypeBytecode;
use crate::constants::errors;
use crate::results::Signal;
use crate::values::{ListValue, TypeValue, Value};
use crate::values::dict_value::{DictKey, DictValue};
use super::{MAX_BYTES, invalid};

/// Deepest nesting of arrays and objects `ParseJSON` reads.
const MAX_JSON_DEPTH: usize = 128;

pub(super) struct JsonParser<'a> {
    pub(super) bytes: &'a [u8],
    pub(super) at: usize,
    pub(super) depth: usize,
}

impl JsonParser<'_> {
    pub(super) fn document(&mut self) -> Result<Value, String> {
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

    pub(super) fn value(&mut self) -> Result<Value, String> {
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

    pub(super) fn string(&mut self) -> Result<String, String> {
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
pub(super) fn write_json(value: &Value, out: &mut String, depth: usize) -> Result<(), Signal> {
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
            entries.sort_by(|a, b| crate::operations::builtins::read_methods::dict_key_order(a.0, b.0));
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
