//! Conversions of the numbers, booleans, characters and texts.

use crate::bytecodes::TypeBytecode;
use crate::results::Element;
use crate::utils::chars::character_to_utf8;
use crate::values::{
    ErrorValue, FunctionValue, ListValue, ReferenceValue, SetValue, StructValue, TypeValue, Value,
};
use crate::values::dict_value::DictValue;

pub(super) fn convert_null(target: &TypeValue) -> Option<Element> {
    if !target.is_nullable {
        return None;
    }

    let value = match target.kind {
        TypeBytecode::Null | TypeBytecode::Any => Value::Null,
        TypeBytecode::Int => Value::Integer(None),
        TypeBytecode::UnsignedInt => Value::UnsignedInteger(None),
        TypeBytecode::Float => Value::Float(None),
        TypeBytecode::Bool => Value::Boolean(None),
        TypeBytecode::Char => Value::Character(None),
        TypeBytecode::String => Value::String(None),
        TypeBytecode::Error => Value::Error(Box::new(ErrorValue::empty_null())),
        TypeBytecode::Type => Value::Type(Box::new(TypeValue::new(
            TypeBytecode::Null,
            target.is_nullable,
        ))),
        TypeBytecode::Reference => {
            let inner = target.contained.first()?.clone();
            Value::Reference(Box::new(ReferenceValue {
                index: None,
                r#type: inner,
                path: Vec::new(),
            }))
        }
        TypeBytecode::List => {
            let inner = target.contained.first()?.clone();
            Value::List(Box::new(ListValue {
                items: None,
                r#type: inner,
            }))
        }
        TypeBytecode::Dict => {
            let key_type = target.contained.first()?.clone();
            let value_type = target.contained.get(1)?.clone();
            Value::Dict(Box::new(DictValue {
                entries: None,
                key_type,
                value_type,
            }))
        }
        TypeBytecode::Function => {
            target.contained.first()?;
            Value::Function(Box::new(FunctionValue {
                address: None,
                r#type: TypeValue::with_contained(
                    TypeBytecode::Function,
                    false,
                    target.contained.clone(),
                ),
            }))
        }
        TypeBytecode::Struct => Value::Struct(Box::new(StructValue {
            name: target.struct_name.clone()?,
            fields: None,
        })),
        TypeBytecode::Set => Value::Set(Box::new(SetValue::new(None, target.contained.first()?.clone()))),
    };
    Some(Element::init(value))
}

pub(super) fn convert_integer(left: Option<i64>, target: &TypeValue, auto: bool) -> Option<Element> {
    if let Some(value) = left {
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Int => Value::Integer(Some(value)),
            TypeBytecode::UnsignedInt => {
                if value < 0 {
                    return None;
                }
                Value::UnsignedInteger(Some(value as u64))
            }
            TypeBytecode::Float => Value::Float(Some(value as f64)),
            TypeBytecode::Bool => Value::Boolean(Some(value != 0)),
            TypeBytecode::Char => {
                if value < 0 || value > i64::from(u32::MAX) {
                    return None;
                }
                Value::Character(Some(value as u32))
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::string(value.to_string())
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(
                    TypeBytecode::Int,
                    target.is_nullable,
                )))
            }
            _ => return None,
        };
        Some(Element::init(value))
    } else {
        if !target.is_nullable {
            return None;
        }
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Int => Value::Integer(None),
            TypeBytecode::UnsignedInt => Value::UnsignedInteger(None),
            TypeBytecode::Float => Value::Float(None),
            TypeBytecode::Bool => Value::Boolean(None),
            TypeBytecode::Char => Value::Character(None),
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::String(None)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::Int, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    }
}

pub(super) fn convert_unsigned_integer(left: Option<u64>, target: &TypeValue, auto: bool) -> Option<Element> {
    if let Some(value) = left {
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::UnsignedInt => Value::UnsignedInteger(Some(value)),
            TypeBytecode::Int => {
                if value > i64::MAX as u64 {
                    return None;
                }
                Value::Integer(Some(value as i64))
            }
            TypeBytecode::Float => Value::Float(Some(value as f64)),
            TypeBytecode::Bool => Value::Boolean(Some(value != 0)),
            TypeBytecode::Char => {
                if value > u64::from(u32::MAX) {
                    return None;
                }
                Value::Character(Some(value as u32))
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::string(value.to_string())
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(
                    TypeBytecode::UnsignedInt,
                    target.is_nullable,
                )))
            }
            _ => return None,
        };
        Some(Element::init(value))
    } else {
        if !target.is_nullable {
            return None;
        }
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::UnsignedInt => Value::UnsignedInteger(None),
            TypeBytecode::Int => Value::Integer(None),
            TypeBytecode::Float => Value::Float(None),
            TypeBytecode::Bool => Value::Boolean(None),
            TypeBytecode::Char => Value::Character(None),
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::String(None)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::UnsignedInt, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    }
}

pub(super) fn convert_float(left: Option<f64>, target: &TypeValue, auto: bool) -> Option<Element> {
    if let Some(value) = left {
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Float => Value::Float(Some(value)),
            TypeBytecode::Int => Value::Integer(Some(value as i64)),
            TypeBytecode::UnsignedInt => {
                if value < 0.0 {
                    return None;
                }
                Value::UnsignedInteger(Some(value as u64))
            }
            TypeBytecode::Bool => Value::Boolean(Some(value != 0.0)),
            TypeBytecode::Char => {
                if auto || value < 0.0 {
                    return None;
                }
                Value::Character(Some(value as u32))
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::string(value.to_string())
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(
                    TypeBytecode::Float,
                    target.is_nullable,
                )))
            }
            _ => return None,
        };
        Some(Element::init(value))
    } else {
        if !target.is_nullable {
            return None;
        }
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Float => Value::Float(None),
            TypeBytecode::Int => Value::Integer(None),
            TypeBytecode::UnsignedInt => Value::UnsignedInteger(None),
            TypeBytecode::Bool => Value::Boolean(None),
            TypeBytecode::Char => {
                if auto {
                    return None;
                }
                Value::Character(None)
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::String(None)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::Float, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    }
}

pub(super) fn convert_boolean(left: Option<bool>, target: &TypeValue, auto: bool) -> Option<Element> {
    if let Some(value) = left {
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Bool => Value::Boolean(Some(value)),
            TypeBytecode::Int => Value::Integer(Some(i64::from(value))),
            TypeBytecode::UnsignedInt => Value::UnsignedInteger(Some(u64::from(value))),
            TypeBytecode::Float => Value::Float(Some(f64::from(u8::from(value)))),
            TypeBytecode::Char => {
                if auto {
                    return None;
                }
                Value::Character(Some(u32::from(value)))
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::string(value.to_string())
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(
                    TypeBytecode::Bool,
                    target.is_nullable,
                )))
            }
            _ => return None,
        };
        Some(Element::init(value))
    } else {
        if !target.is_nullable {
            return None;
        }
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Bool => Value::Boolean(None),
            TypeBytecode::Int => Value::Integer(None),
            TypeBytecode::UnsignedInt => Value::UnsignedInteger(None),
            TypeBytecode::Float => Value::Float(None),
            TypeBytecode::Char => {
                if auto {
                    return None;
                }
                Value::Character(None)
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::String(None)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::Bool, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    }
}

pub(super) fn convert_character(left: Option<u32>, target: &TypeValue, auto: bool) -> Option<Element> {
    if let Some(value) = left {
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Char => Value::Character(Some(value)),
            TypeBytecode::Int => Value::Integer(Some(i64::from(value))),
            TypeBytecode::UnsignedInt => Value::UnsignedInteger(Some(u64::from(value))),
            TypeBytecode::Float => Value::Float(Some(f64::from(value))),
            TypeBytecode::Bool => {
                if auto {
                    return None;
                }
                Value::Boolean(Some(value != 0))
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                let mut buf = [0u8; 4];
                let s = character_to_utf8(value, &mut buf);
                Value::string(s)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(
                    TypeBytecode::Char,
                    target.is_nullable,
                )))
            }
            _ => return None,
        };
        Some(Element::init(value))
    } else {
        if !target.is_nullable {
            return None;
        }
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::Char => Value::Character(None),
            TypeBytecode::Int => Value::Integer(None),
            TypeBytecode::UnsignedInt => Value::UnsignedInteger(None),
            TypeBytecode::Float => Value::Float(None),
            TypeBytecode::Bool => {
                if auto {
                    return None;
                }
                Value::Boolean(None)
            }
            TypeBytecode::String => {
                if auto {
                    return None;
                }
                Value::String(None)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::Char, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    }
}

pub(super) fn convert_string(left: Option<&str>, target: &TypeValue, auto: bool) -> Option<Element> {
    if let Some(value) = left {
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::String => Value::string(value),
            TypeBytecode::Bool => {
                if auto {
                    return None;
                }
                Value::Boolean(Some(!value.is_empty()))
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::String, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    } else {
        if !target.is_nullable {
            return None;
        }
        let value = match target.kind {
            TypeBytecode::Any | TypeBytecode::String => Value::String(None),
            TypeBytecode::Bool => {
                if auto {
                    return None;
                }
                Value::Boolean(None)
            }
            TypeBytecode::Type => {
                if auto {
                    return None;
                }
                Value::Type(Box::new(TypeValue::new(TypeBytecode::String, false)))
            }
            _ => return None,
        };
        Some(Element::init(value))
    }
}
