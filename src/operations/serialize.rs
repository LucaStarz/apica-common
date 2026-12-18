//! `value.serialize()` and `text.deserialize()`: values to text and back.
//!
//! The text keeps the exact type of every value, so a deserialized value is the
//! serialized one:
//!
//! ```text
//! null              a null value; null<int>, null<list<int!>> for a typed null
//! -12   12u   1.5   an int, a uint (`u`), a float (`.`, an exponent, inf, -inf, NaN)
//! true  'a'  "text" a bool, a char, a string ("\n", "\t", "\\", "\"", "\u{1F600}")
//! list<int!>[1, 2]
//! dict<string!, uint!>{"a": 1u, "b": 2u}
//! set<int!>{1, 2}
//! struct<Player>{name: "Ada", lives: 3u}
//! ```
//!
//! Functions, references, types and errors cannot be serialized (only their null
//! values can).

use std::collections::HashMap;
use std::fmt::Write;

use crate::bytecodes::TypeBytecode;
use crate::constants::errors;
use crate::operations::convert;
use crate::results::{Element, Signal};
use crate::values::dict_value::{DictKey, DictValue};
use crate::values::{ListValue, SetValue, StructValue, TypeValue, Value};

/// Deepest nesting of lists, dictionaries and structures `deserialize` reads.
pub const MAX_DEPTH: usize = 256;

fn error(details: impl Into<String>) -> Signal {
    Signal::error(errors::SERIALIZATION_ERROR, details)
}

/// The text of `value`.
pub fn serialize(value: &Value) -> Result<String, Signal> {
    let mut out = String::new();
    write_value(&mut out, value, 0)?;
    Ok(out)
}

/// The value written in `text` by [`serialize`].
pub fn deserialize(text: &str) -> Result<Value, Signal> {
    let mut reader = Reader { text, pos: 0 };
    let value = reader.value(0)?;
    reader.skip_spaces();
    if reader.pos < text.len() {
        return Err(reader.error("unexpected text after the value"));
    }
    Ok(value)
}

/// Type of a null `value`, written after `null<…>`.
fn null_type(value: &Value) -> TypeValue {
    let simple = |kind| TypeValue::new(kind, true);
    match value {
        Value::Integer(_) => simple(TypeBytecode::Int),
        Value::UnsignedInteger(_) => simple(TypeBytecode::UnsignedInt),
        Value::Float(_) => simple(TypeBytecode::Float),
        Value::Boolean(_) => simple(TypeBytecode::Bool),
        Value::Character(_) => simple(TypeBytecode::Char),
        Value::String(_) => simple(TypeBytecode::String),
        Value::Error(_) => simple(TypeBytecode::Error),
        Value::Type(_) => simple(TypeBytecode::Type),
        Value::Reference(r) => TypeValue::with_contained(TypeBytecode::Reference, true, vec![r.r#type.clone()]),
        Value::List(l) => TypeValue::with_contained(TypeBytecode::List, true, vec![l.r#type.clone()]),
        Value::Dict(d) => {
            TypeValue::with_contained(TypeBytecode::Dict, true, vec![d.key_type.clone(), d.value_type.clone()])
        }
        Value::Function(f) => {
            let mut signature = f.r#type.clone();
            signature.is_nullable = true;
            signature
        }
        Value::Struct(s) => TypeValue::structure(s.name.clone(), true),
        Value::Set(s) => TypeValue::with_contained(TypeBytecode::Set, true, vec![s.r#type.clone()]),
        Value::Null => simple(TypeBytecode::Null),
    }
}

fn write_value(out: &mut String, value: &Value, depth: usize) -> Result<(), Signal> {
    if depth > MAX_DEPTH {
        return Err(error(format!("values nested deeper than {MAX_DEPTH} levels")));
    }
    if value.is_null() {
        out.push_str("null");
        if !matches!(value, Value::Null) {
            let _ = write!(out, "<{}>", null_type(value));
        }
        return Ok(());
    }
    match value {
        Value::Integer(Some(i)) => {
            let _ = write!(out, "{i}");
        }
        Value::UnsignedInteger(Some(u)) => {
            let _ = write!(out, "{u}u");
        }
        // `{:?}` always shows a float as one (`1.0`, `1e300`, `inf`, `NaN`) and reads
        // back exactly.
        Value::Float(Some(f)) => {
            let _ = write!(out, "{f:?}");
        }
        Value::Boolean(Some(b)) => {
            let _ = write!(out, "{b}");
        }
        Value::Character(Some(c)) => {
            out.push('\'');
            match char::from_u32(*c) {
                Some(ch) => write_char(out, ch, '\''),
                None => {
                    let _ = write!(out, "\\u{{{c:X}}}");
                }
            }
            out.push('\'');
        }
        Value::String(Some(s)) => {
            out.push('"');
            for ch in s.chars() {
                write_char(out, ch, '"');
            }
            out.push('"');
        }
        Value::List(list) => {
            let _ = write!(out, "list<{}>[", list.r#type);
            for (i, item) in list.items.iter().flatten().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_value(out, item, depth + 1)?;
            }
            out.push(']');
        }
        Value::Set(set) => {
            let _ = write!(out, "set<{}>{{", set.r#type);
            for (i, item) in set.sorted_values().into_iter().flatten().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_value(out, &item, depth + 1)?;
            }
            out.push('}');
        }
        Value::Dict(dict) => {
            let _ = write!(out, "dict<{}, {}>{{", dict.key_type, dict.value_type);
            let mut entries: Vec<_> = dict.entries.iter().flatten().collect();
            entries.sort_by(|a, b| key_order(a.0, b.0));
            for (i, (key, item)) in entries.into_iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_value(out, &key.to_value(), depth + 1)?;
                out.push_str(": ");
                write_value(out, item, depth + 1)?;
            }
            out.push('}');
        }
        Value::Struct(instance) => {
            let _ = write!(out, "struct<{}>{{", instance.name);
            for (i, (name, field)) in instance.fields.iter().flatten().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                let _ = write!(out, "{name}: ");
                write_value(out, field, depth + 1)?;
            }
            out.push('}');
        }
        Value::Function(_) => return Err(error("a function cannot be serialized")),
        Value::Reference(_) => return Err(error("a reference cannot be serialized")),
        Value::Type(_) => return Err(error("a type cannot be serialized")),
        Value::Error(_) => return Err(error("an error cannot be serialized")),
        _ => unreachable!("null values are written above"),
    }
    Ok(())
}

fn write_char(out: &mut String, ch: char, quote: char) {
    match ch {
        '\\' => out.push_str("\\\\"),
        '\n' => out.push_str("\\n"),
        '\r' => out.push_str("\\r"),
        '\t' => out.push_str("\\t"),
        c if c == quote => {
            out.push('\\');
            out.push(c);
        }
        c if c.is_control() => {
            let _ = write!(out, "\\u{{{:X}}}", c as u32);
        }
        c => out.push(c),
    }
}

/// Dictionary keys in a stable order: numbers, booleans, characters, then strings.
fn key_order(a: &DictKey, b: &DictKey) -> std::cmp::Ordering {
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

struct Reader<'t> {
    text: &'t str,
    pos: usize,
}

impl Reader<'_> {
    fn error(&self, what: &str) -> Signal {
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

    fn value(&mut self, depth: usize) -> Result<Value, Signal> {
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

    fn string(&mut self) -> Result<String, Signal> {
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

    fn list(&mut self, depth: usize) -> Result<Value, Signal> {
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

    fn set(&mut self, depth: usize) -> Result<Value, Signal> {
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

    fn dict(&mut self, depth: usize) -> Result<Value, Signal> {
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

    fn structure(&mut self, depth: usize) -> Result<Value, Signal> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::FunctionValue;

    fn round_trip(value: Value) -> String {
        let text = serialize(&value).unwrap();
        assert_eq!(deserialize(&text).unwrap(), value, "{text}");
        text
    }

    fn list(ty: TypeValue, items: Vec<Value>) -> Value {
        Value::List(Box::new(ListValue { items: Some(items), r#type: ty }))
    }

    #[test]
    fn scalars() {
        assert_eq!(round_trip(Value::Null), "null");
        assert_eq!(round_trip(Value::Integer(Some(-12))), "-12");
        assert_eq!(round_trip(Value::Integer(Some(i64::MIN))), i64::MIN.to_string());
        assert_eq!(round_trip(Value::UnsignedInteger(Some(u64::MAX))), format!("{}u", u64::MAX));
        assert_eq!(round_trip(Value::Float(Some(1.0))), "1.0");
        assert_eq!(round_trip(Value::Float(Some(-0.1))), "-0.1");
        assert_eq!(round_trip(Value::Float(Some(1e300))), "1e300");
        assert_eq!(round_trip(Value::Float(Some(f64::NEG_INFINITY))), "-inf");
        assert!(matches!(deserialize(&serialize(&Value::Float(Some(f64::NAN))).unwrap()), Ok(Value::Float(Some(f))) if f.is_nan()));
        assert_eq!(round_trip(Value::Boolean(Some(false))), "false");
        assert_eq!(round_trip(Value::Character(Some('\'' as u32))), r"'\''");
        assert_eq!(round_trip(Value::Character(Some(0xD800))), r"'\u{D800}'");
        assert_eq!(round_trip(Value::string("a \"b\"\n\\ é\u{1}")), r#""a \"b\"\n\\ é\u{1}""#);
        assert_eq!(round_trip(Value::Integer(None)), "null<int>");
        assert_eq!(round_trip(Value::String(None)), "null<string>");
    }

    #[test]
    fn containers_and_structures() {
        let int = TypeValue::new(TypeBytecode::Int, false);
        let numbers = list(int.clone(), vec![Value::Integer(Some(1)), Value::Integer(Some(-2))]);
        assert_eq!(round_trip(numbers.clone()), "list<int!>[1, -2]");
        let nested = list(TypeValue::with_contained(TypeBytecode::List, false, vec![int.clone()]), vec![numbers]);
        assert_eq!(round_trip(nested), "list<list<int!>!>[list<int!>[1, -2]]");
        assert_eq!(round_trip(list(int.clone(), vec![])), "list<int!>[]");

        let mut entries = HashMap::new();
        entries.insert(DictKey::String("b".into()), Value::UnsignedInteger(Some(2)));
        entries.insert(DictKey::String("a".into()), Value::UnsignedInteger(None));
        let dict = Value::Dict(Box::new(DictValue {
            key_type: TypeValue::new(TypeBytecode::String, false),
            value_type: TypeValue::new(TypeBytecode::UnsignedInt, true),
            entries: Some(entries),
        }));
        assert_eq!(round_trip(dict), r#"dict<string!, uint>{"a": null<uint>, "b": 2u}"#);

        let player = Value::Struct(Box::new(StructValue {
            name: "src/game::Player".into(),
            fields: Some(vec![
                ("name".into(), Value::string("Ada")),
                ("position".into(), list(TypeValue::new(TypeBytecode::Float, false), vec![Value::Float(Some(1.5))])),
                ("friend".into(), Value::Struct(Box::new(StructValue { name: "src/game::Player".into(), fields: None }))),
            ]),
        }));
        assert_eq!(
            round_trip(player),
            r#"struct<src/game::Player>{name: "Ada", position: list<float!>[1.5], friend: null<struct<src/game::Player>>}"#
        );
        // Spaces and line breaks are allowed between the parts.
        assert_eq!(
            deserialize(" list < int! > [ 1 ,\n 2 ] ").unwrap(),
            list(int, vec![Value::Integer(Some(1)), Value::Integer(Some(2))])
        );
    }

    #[test]
    fn values_that_cannot_be_serialized() {
        let function = Value::Function(Box::new(FunctionValue {
            address: Some(4),
            r#type: TypeValue::with_contained(TypeBytecode::Function, false, vec![TypeValue::new(TypeBytecode::Null, true)]),
        }));
        assert!(serialize(&function).is_err());
        assert!(serialize(&list(TypeValue::new(TypeBytecode::Any, true), vec![function])).is_err());
        assert!(serialize(&Value::Type(Box::new(TypeValue::new(TypeBytecode::Int, false)))).is_err());
        // A null function can: a structure may hold one.
        let null_function = Value::Function(Box::new(FunctionValue {
            address: None,
            r#type: TypeValue::with_contained(TypeBytecode::Function, false, vec![TypeValue::new(TypeBytecode::Null, true)]),
        }));
        assert_eq!(round_trip(null_function), "null<function<null>>");
    }

    #[test]
    fn invalid_texts() {
        for text in [
            "", "nul", "12x", "-3u", "1.2.3", "\"abc", "'ab'", "''", "list<int!>[1, null]", "list<int!>[\"a\"]",
            "list<int!>[1", "dict<list<int!>!, int!>{}", "struct<>{}", "struct<A>{x: 1, x: 2}", "null<int!>", "1 2",
            "list<foo>[]", "dict<int!>{}", "\"\\q\"", "\"\\u{D800}\"",
        ] {
            let result = deserialize(text);
            assert!(result.is_err(), "`{text}` gave {result:?}");
            let Value::Error(e) = result.unwrap_err().value else { panic!("{text}") };
            assert_eq!(e.name.as_deref(), Some(errors::SERIALIZATION_ERROR), "{text}");
        }
        let deep = format!("{}{}", "list<any>[".repeat(MAX_DEPTH + 2), "]".repeat(MAX_DEPTH + 2));
        assert!(deserialize(&deep).is_err());
        // An `int` read into a `float` list is converted, like a pushed value.
        assert_eq!(
            deserialize("list<float!>[1]").unwrap(),
            list(TypeValue::new(TypeBytecode::Float, false), vec![Value::Float(Some(1.0))])
        );
    }
}
