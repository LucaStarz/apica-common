mod collections;
mod others;
mod scalars;

use crate::results::{Element, OperationResult, Signal};
use crate::values::{TypeValue, Value};
use collections::{convert_dict, convert_list, convert_set, convert_struct};
use others::{convert_error, convert_function, convert_reference, convert_type};
use scalars::{
    convert_boolean, convert_character, convert_float, convert_integer, convert_null,
    convert_string, convert_unsigned_integer,
};

pub fn convert(left: &Element, target: &TypeValue, auto: bool) -> OperationResult {
    let result = match &left.value {
        Value::Null => convert_null(target),
        Value::Integer(value) => convert_integer(*value, target, auto),
        Value::UnsignedInteger(value) => convert_unsigned_integer(*value, target, auto),
        Value::Float(value) => convert_float(*value, target, auto),
        Value::Boolean(value) => convert_boolean(*value, target, auto),
        Value::Character(value) => convert_character(*value, target, auto),
        Value::String(value) => convert_string(value.as_deref(), target, auto),
        Value::Error(value) => convert_error(value, target, auto),
        Value::Type(value) => convert_type(value, target, auto),
        Value::Reference(value) => convert_reference(value, target, auto),
        Value::List(value) => convert_list(value, target, auto),
        Value::Dict(value) => convert_dict(value, target, auto),
        Value::Function(value) => convert_function(value, target, auto),
        Value::Struct(value) => convert_struct(value, target, auto),
        Value::Set(value) => convert_set(value, target, auto),
    };

    match result {
        Some(element) => Ok(element),
        None => Err(Signal::conversion_operation_error(left, target)),
    }
}
