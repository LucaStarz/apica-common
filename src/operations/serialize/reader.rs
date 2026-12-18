//! Values read back from their text.

use std::collections::HashMap;
use crate::bytecodes::TypeBytecode;
use crate::operations::convert;
use crate::results::{Element, Signal};
use crate::values::{ListValue, SetValue, StructValue, TypeValue, Value};
use crate::values::dict_value::{DictKey, DictValue};
use super::{MAX_DEPTH, error};

/// The value written in `text` by [`serialize`](super::serialize).
pub fn deserialize(text: &str) -> Result<Value, Signal> {
    let mut reader = Reader { text, pos: 0 };
    let value = reader.value(0)?;
    reader.skip_spaces();
    if reader.pos < text.len() {
        return Err(reader.error("unexpected text after the value"));
    }
    Ok(value)
}

struct Reader<'t> {
    pub(super) text: &'t str,
    pos: usize,
}

impl Reader<'_> {
    pub(super) fn error(&self, what: &str) -> Signal {
        error(format!("invalid serialized value at character {}: {what}", self.text[..self.pos].chars().count()))
    }

    fn rest(&self) -> &str {
        &self.text[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn skip_spaces(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
    }

    fn expect(&mut self, wanted: char) -> Result<(), Signal> {
        self.skip_spaces();
        if self.peek() == Some(wanted) {
            self.bump();
            Ok(())
        } else {
            Err(self.error(&format!("expected `{wanted}`")))
        }
    }

    /// Consumes `wanted` if it comes next.
    fn eat(&mut self, wanted: char) -> bool {
        self.skip_spaces();
        if self.peek() == Some(wanted) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn word(&mut self) -> &str {
        self.skip_spaces();
        let start = self.pos;
        while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
            self.bump();
        }
        &self.text[start..self.pos]
    }

    pub(super) fn value(&mut self, depth: usize) -> Result<Value, Signal> {
        if depth > MAX_DEPTH {
            return Err(self.error(&format!("values nested deeper than {MAX_DEPTH} levels")));
        }
        self.skip_spaces();
        match self.peek() {
            Some('"') => self.string().map(Value::string),
            Some('\'') => self.character(),
            Some(c) if c.is_ascii_digit() || c == '-' || c == '+' => self.number(),
            Some(c) if c.is_alphabetic() => {
                let start = self.pos;
                match self.word() {
                    "null" => self.null(),
                    "true" => Ok(Value::Boolean(Some(true))),
                    "false" => Ok(Value::Boolean(Some(false))),
                    "inf" | "NaN" => {
                        self.pos = start;
                        self.number()
                    }
                    "list" => self.list(depth),
                    "dict" => self.dict(depth),
                    "set" => self.set(depth),
                    "struct" => self.structure(depth),
                    _ => {
                        self.pos = start;
                        Err(self.error("unknown value"))
                    }
                }
            }
            Some(_) => Err(self.error("unknown value")),
            None => Err(self.error("missing value")),
        }
    }

    fn null(&mut self) -> Result<Value, Signal> {
        self.skip_spaces();
        if self.peek() != Some('<') {
            return Ok(Value::Null);
        }
        self.bump();
        let ty = self.type_value(0)?;
        self.expect('>')?;
        if !ty.is_nullable {
            return Err(self.error("the type of a null value must be nullable"));
        }
        convert(&Element::init(Value::Null), &ty, false)
            .map(|e| e.value)
            .map_err(|_| self.error(&format!("no null value of type {ty}")))
    }

    fn number(&mut self) -> Result<Value, Signal> {
        let start = self.pos;
        if matches!(self.peek(), Some('-' | '+')) {
            self.bump();
        }
        let mut previous = ' ';
        while let Some(c) = self.peek() {
            let exponent_sign = matches!(c, '-' | '+') && matches!(previous, 'e' | 'E');
            if !(c.is_ascii_alphanumeric() || c == '.' || exponent_sign) {
                break;
            }
            previous = c;
            self.bump();
        }
        let token = &self.text[start..self.pos];
        let invalid = || error(format!("invalid number `{token}`"));
        if let Some(digits) = token.strip_suffix('u') {
            if digits.starts_with(['-', '+']) {
                return Err(invalid());
            }
            return digits.parse().map(|u| Value::UnsignedInteger(Some(u))).map_err(|_| invalid());
        }
        let unsigned = token.trim_start_matches(['-', '+']);
        if unsigned == "inf" || unsigned == "NaN" || token.contains(['.', 'e', 'E']) {
            return token.parse().map(|f| Value::Float(Some(f))).map_err(|_| invalid());
        }
        token.parse().map(|i| Value::Integer(Some(i))).map_err(|_| invalid())
    }

    /// The character after a `\` in a string or a character.
    fn escape(&mut self) -> Result<u32, Signal> {
        match self.bump() {
            Some('n') => Ok('\n' as u32),
            Some('r') => Ok('\r' as u32),
            Some('t') => Ok('\t' as u32),
            Some('0') => Ok(0),
            Some(c @ ('\\' | '"' | '\'')) => Ok(c as u32),
            Some('u') => {
                if self.bump() != Some('{') {
                    return Err(self.error("expected `{` after `\\u`"));
                }
                let start = self.pos;
                while self.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                    self.bump();
                }
                let digits = &self.text[start..self.pos];
                if self.bump() != Some('}') || digits.is_empty() || digits.len() > 8 {
                    return Err(self.error("invalid `\\u{…}` escape"));
                }
                u32::from_str_radix(digits, 16).map_err(|_| self.error("invalid `\\u{…}` escape"))
            }
            _ => Err(self.error("unknown escape")),
        }
    }

    pub(super) fn string(&mut self) -> Result<String, Signal> {
        self.bump();
        let mut out = String::new();
        loop {
            match self.bump() {
                Some('"') => return Ok(out),
                Some('\\') => {
                    let code = self.escape()?;
                    out.push(char::from_u32(code).ok_or_else(|| self.error("invalid character in a string"))?);
                }
                Some(c) => out.push(c),
                None => return Err(self.error("unterminated string")),
            }
        }
    }

    fn character(&mut self) -> Result<Value, Signal> {
        self.bump();
        let code = match self.bump() {
            Some('\\') => self.escape()?,
            Some('\'') | None => return Err(self.error("empty character")),
            Some(c) => c as u32,
        };
        if self.bump() != Some('\'') {
            return Err(self.error("unterminated character"));
        }
        Ok(Value::Character(Some(code)))
    }

    /// A type as `TypeValue` displays it: `int!`, `list<string!>`, `struct<a::B>!`.
    fn type_value(&mut self, depth: usize) -> Result<TypeValue, Signal> {
        if depth > MAX_DEPTH {
            return Err(self.error(&format!("types nested deeper than {MAX_DEPTH} levels")));
        }
        let name = self.word().to_string();
        let mut ty = if name == "struct" {
            self.expect('<')?;
            let start = self.pos;
            while self.peek().is_some_and(|c| c != '>') {
                self.bump();
            }
            let struct_name = self.text[start..self.pos].trim();
            if struct_name.is_empty() {
                return Err(self.error("missing structure name"));
            }
            let ty = TypeValue::structure(struct_name, true);
            self.expect('>')?;
            ty
        } else {
            let kind = match name.as_str() {
                "null" => TypeBytecode::Null,
                _ => TypeBytecode::from_name(&name).ok_or_else(|| self.error(&format!("unknown type `{name}`")))?,
            };
            let mut contained = Vec::new();
            if self.eat('<') {
                loop {
                    contained.push(self.type_value(depth + 1)?);
                    if !self.eat(',') {
                        break;
                    }
                }
                self.expect('>')?;
            }
            let expected = match kind {
                TypeBytecode::List | TypeBytecode::Reference | TypeBytecode::Set => contained.len() == 1,
                TypeBytecode::Dict => contained.len() == 2,
                TypeBytecode::Function => !contained.is_empty(),
                _ => contained.is_empty(),
            };
            if !expected {
                return Err(self.error(&format!("wrong number of types in `{name}<…>`")));
            }
            TypeValue::with_contained(kind, true, contained)
        };
        if ty.kind != TypeBytecode::Null && self.eat('!') {
            ty.is_nullable = false;
        }
        Ok(ty)
    }

    /// `value` as an element of type `ty`.
    fn element(&self, value: Value, ty: &TypeValue) -> Result<Value, Signal> {
        if value.is_null() && !ty.is_nullable {
            return Err(self.error(&format!("null value where {ty} is expected")));
        }
        convert(&Element::init(value), ty, true)
            .map(|e| e.value)
            .map_err(|_| self.error(&format!("value of the wrong type where {ty} is expected")))
    }

    pub(super) fn list(&mut self, depth: usize) -> Result<Value, Signal> {
        self.expect('<')?;
        let ty = self.type_value(depth + 1)?;
        self.expect('>')?;
        self.expect('[')?;
        let mut items = Vec::new();
        if !self.eat(']') {
            loop {
                let item = self.value(depth + 1)?;
                items.push(self.element(item, &ty)?);
                if !self.eat(',') {
                    break;
                }
            }
            self.expect(']')?;
        }
        Ok(Value::List(Box::new(ListValue { items: Some(items), r#type: ty })))
    }

    pub(super) fn set(&mut self, depth: usize) -> Result<Value, Signal> {
        self.expect('<')?;
        let ty = self.type_value(depth + 1)?;
        self.expect('>')?;
        self.expect('{')?;
        let mut items = std::collections::HashSet::new();
        if !self.eat('}') {
            loop {
                let item = self.value(depth + 1)?;
                let item = self.element(item, &ty)?;
                items.insert(DictKey::from_value(&item).map_err(|_| self.error("invalid set element"))?);
                if !self.eat(',') {
                    break;
                }
            }
            self.expect('}')?;
        }
        Ok(Value::Set(Box::new(SetValue::new(Some(items), ty))))
    }

    pub(super) fn dict(&mut self, depth: usize) -> Result<Value, Signal> {
        self.expect('<')?;
        let key_type = self.type_value(depth + 1)?;
        self.expect(',')?;
        let value_type = self.type_value(depth + 1)?;
        self.expect('>')?;
        if !matches!(
            key_type.kind,
            TypeBytecode::Int | TypeBytecode::UnsignedInt | TypeBytecode::Bool | TypeBytecode::Char
                | TypeBytecode::String | TypeBytecode::Any
        ) {
            return Err(self.error(&format!("{key_type} cannot be a dictionary key")));
        }
        self.expect('{')?;
        let mut entries = HashMap::new();
        if !self.eat('}') {
            loop {
                let key = self.value(depth + 1)?;
                let key = self.element(key, &key_type)?;
                let key = DictKey::from_value(&key).map_err(|_| self.error("invalid dictionary key"))?;
                self.expect(':')?;
                let item = self.value(depth + 1)?;
                entries.insert(key, self.element(item, &value_type)?);
                if !self.eat(',') {
                    break;
                }
            }
            self.expect('}')?;
        }
        Ok(Value::Dict(Box::new(DictValue { key_type, value_type, entries: Some(entries) })))
    }

    pub(super) fn structure(&mut self, depth: usize) -> Result<Value, Signal> {
        self.expect('<')?;
        self.skip_spaces();
        let start = self.pos;
        while self.peek().is_some_and(|c| c != '>') {
            self.bump();
        }
        let name: crate::values::Text = self.text[start..self.pos].trim().into();
        if name.is_empty() {
            return Err(self.error("missing structure name"));
        }
        self.expect('>')?;
        self.expect('{')?;
        let mut fields: Vec<(crate::values::Text, Value)> = Vec::new();
        if !self.eat('}') {
            loop {
                let field = self.word().to_string();
                if field.is_empty() {
                    return Err(self.error("expected a field name"));
                }
                if fields.iter().any(|(n, _)| **n == *field) {
                    return Err(self.error(&format!("field `{field}` given twice")));
                }
                self.expect(':')?;
                let value = self.value(depth + 1)?;
                fields.push((field.into(), value));
                if !self.eat(',') {
                    break;
                }
            }
            self.expect('}')?;
        }
        Ok(Value::Struct(Box::new(StructValue { name, fields: Some(fields) })))
    }
}
