//! Values written as text.

use std::fmt::Write as _;
use crate::bytecodes::TypeBytecode;
use crate::results::Signal;
use crate::values::{TypeValue, Value};
use crate::values::dict_value::DictKey;
use super::{MAX_DEPTH, error};

/// The text of `value`.
pub fn serialize(value: &Value) -> Result<String, Signal> {
    let mut out = String::new();
    write_value(&mut out, value, 0)?;
    Ok(out)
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
