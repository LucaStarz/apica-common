use crate::results::Element;
use crate::utils::chars::character_to_utf8;
use crate::values::{ErrorValue, ListValue, ReferenceStep, SetValue, StructValue, TypeValue, Value};
use crate::values::dict_value::DictValue;

#[inline]
pub fn repr(elem: &Element) -> String {
    repr_value(&elem.value)
}

pub fn repr_value(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Integer(Some(value)) => value.to_string(),
        Value::Integer(None) => "null".to_string(),
        Value::UnsignedInteger(Some(value)) => value.to_string(),
        Value::UnsignedInteger(None) => "null".to_string(),
        Value::Float(Some(value)) => {
            if value.fract() == 0.0 && value.is_finite() {
                format!("{value:.1}")
            } else {
                value.to_string()
            }
        }
        Value::Float(None) => "null".to_string(),
        Value::Boolean(Some(value)) => value.to_string(),
        Value::Boolean(None) => "null".to_string(),
        Value::Character(Some(value)) => {
            let mut buffer = [0u8; 4];
            character_to_utf8(*value, &mut buffer).to_string()
        }
        Value::Character(None) => "null".to_string(),
        Value::String(Some(value)) => value.to_string(),
        Value::String(None) => "null".to_string(),
        Value::Error(value) => repr_error(value).unwrap_or_else(|| "null".to_string()),
        Value::Type(value) => repr_type(value),
        Value::Reference(value) => match value.index {
            Some(index) => {
                let mut out = format!("@{index}");
                for step in &value.path {
                    out.push_str(&match step {
                        ReferenceStep::Field(field) => format!(".{field}"),
                        ReferenceStep::Item(index) => format!("[{index}]"),
                        ReferenceStep::Key(key) => format!("[{}]", repr_value(&key.to_value())),
                    });
                }
                out
            }
            None => "null".to_string(),
        },
        Value::List(value) => repr_list(value).unwrap_or_else(|| "null".to_string()),
        Value::Dict(value) => repr_dict(value).unwrap_or_else(|| "null".to_string()),
        Value::Function(value) => match value.address {
            Some(address) => format!("{}@{address}", value.r#type),
            None => "null".to_string(),
        },
        Value::Struct(value) => repr_struct(value).unwrap_or_else(|| "null".to_string()),
        Value::Set(value) => repr_set(value).unwrap_or_else(|| "null".to_string()),
    }
}

/// `Vector2 { x: 1, y: 2 }`; `Empty {}` for a structure without field.
pub fn repr_struct(value: &StructValue) -> Option<String> {
    let fields = value.fields.as_ref()?;
    let mut out = format!("{} {{", value.plain_name());
    for (i, (name, field)) in fields.iter().enumerate() {
        out.push_str(if i == 0 { " " } else { ", " });
        out.push_str(name);
        out.push_str(": ");
        out.push_str(&repr_value(field));
    }
    out.push_str(if fields.is_empty() { "}" } else { " }" });
    Some(out)
}

#[inline]
/// Representation of a type in messages and string conversions: `<list<int!>!>`.
pub fn repr_type(value: &TypeValue) -> String {
    format!("<{value}>")
}

pub fn repr_error(value: &ErrorValue) -> Option<String> {
    let name = value.name.as_deref()?;
    match value.details.as_deref() {
        Some(details) if !details.is_empty() => Some(format!("{name}: {details}")),
        _ => Some(name.to_string()),
    }
}

pub fn repr_list(value: &ListValue) -> Option<String> {
    let items = value.items.as_ref()?;
    let mut out = String::from("[");
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&repr_value(item));
    }
    out.push(']');
    Some(out)
}

/// `{1, 2, 3}`, in the order of the keys of a dictionary.
pub fn repr_set(value: &SetValue) -> Option<String> {
    let items: Vec<String> = value.sorted_values()?.iter().map(repr_value).collect();
    Some(format!("{{{}}}", items.join(", ")))
}

pub fn repr_dict(value: &DictValue) -> Option<String> {
    let entries = value.entries.as_ref()?;
    let mut pairs: Vec<(String, String)> = entries.iter()
        .map(|(k, v)| (repr_value(&k.to_value()), repr_value(v)))
        .collect();
    pairs.sort_by(|a, b| a.0.cmp(&b.0));

    let mut out = String::from("[");
    for (i, (k, v)) in pairs.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }

        out.push_str(k);
        out.push_str(": ");
        out.push_str(v);
    }
    out.push(']');

    Some(out)
}