//! Conversions of the errors, types, references and functions.

use crate::bytecodes::TypeBytecode;
use crate::operations::repr::{repr_error, repr_type};
use crate::results::Element;
use crate::values::{ErrorValue, FunctionValue, ReferenceValue, TypeValue, Value};

pub(super) fn convert_error(left: &ErrorValue, target: &TypeValue, auto: bool) -> Option<Element> {
    if left.name.is_none()
        && !target.is_nullable
        && target.kind != TypeBytecode::Bool
        && target.kind != TypeBytecode::String
        && target.kind != TypeBytecode::Type
    {
        return None;
    }

    let value = match target.kind {
        TypeBytecode::Any | TypeBytecode::Error => Value::Error(Box::new(left.clone())),
        TypeBytecode::Bool => {
            if auto {
                return None;
            }
            Value::Boolean(Some(left.name.is_some()))
        }
        TypeBytecode::String => {
            if auto {
                return None;
            }
            Value::String(repr_error(left).map(Into::into))
        }
        TypeBytecode::Type => {
            if auto {
                return None;
            }
            Value::Type(Box::new(TypeValue::new(TypeBytecode::Error, false)))
        }
        _ => return None,
    };
    Some(Element::init(value))
}

pub(super) fn convert_type(left: &TypeValue, target: &TypeValue, auto: bool) -> Option<Element> {
    let value = match target.kind {
        TypeBytecode::Any => Value::Type(Box::new(left.clone())),
        TypeBytecode::Type => Value::Type(Box::new(TypeValue::new(TypeBytecode::Type, false))),
        TypeBytecode::Bool => {
            if auto {
                return None;
            }
            Value::Boolean(Some(true))
        }
        TypeBytecode::String => {
            if auto {
                return None;
            }
            Value::string(repr_type(left))
        }
        _ => return None,
    };
    Some(Element::init(value))
}

pub(super) fn convert_reference(left: &ReferenceValue, target: &TypeValue, auto: bool) -> Option<Element> {
    let value = match target.kind {
        TypeBytecode::Any => Value::Reference(Box::new(left.clone())),
        TypeBytecode::Reference => {
            let target_inner = target.contained.first()?;
            if left.index.is_none() && !target.is_nullable {
                return None;
            }
            if !target_inner.can_collect(&left.r#type) {
                return None;
            }
            Value::Reference(Box::new(left.clone()))
        }
        TypeBytecode::Bool => {
            if auto {
                return None;
            }
            Value::Boolean(Some(left.index.is_some()))
        }
        TypeBytecode::String => {
            if auto {
                return None;
            }
            Value::String(left.index.map(|idx| format!("@{idx}").into()))
        }
        TypeBytecode::Type => {
            if auto {
                return None;
            }
            Value::Type(Box::new(TypeValue::with_contained(
                TypeBytecode::Reference,
                target.is_nullable,
                vec![left.r#type.clone()],
            )))
        }
        _ => return None,
    };
    Some(Element::init(value))
}

pub(super) fn convert_function(left: &FunctionValue, target: &TypeValue, auto: bool) -> Option<Element> {
    let value = match target.kind {
        TypeBytecode::Any => Value::Function(Box::new(left.clone())),
        TypeBytecode::Function => {
            if left.address.is_none() && !target.is_nullable {
                return None;
            }
            let mut expected = target.clone();
            expected.is_nullable = left.r#type.is_nullable;
            if !expected.can_collect(&left.r#type) {
                return None;
            }
            Value::Function(Box::new(left.clone()))
        }
        TypeBytecode::Bool => {
            if auto {
                return None;
            }
            Value::Boolean(Some(left.address.is_some()))
        }
        TypeBytecode::String => {
            if auto {
                return None;
            }
            Value::String(
                left.address
                    .map(|address| format!("{}@{address}", left.r#type).into()),
            )
        }
        TypeBytecode::Type => {
            if auto {
                return None;
            }
            let mut signature = left.r#type.clone();
            signature.is_nullable = target.is_nullable;
            Value::Type(Box::new(signature))
        }
        _ => return None,
    };
    Some(Element::init(value))
}
