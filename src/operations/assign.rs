use crate::results::{Element, OperationResult, Signal};
use crate::values::{ErrorValue, FunctionValue, ListValue, ReferenceValue, SetValue, StructValue, Text, TypeValue, Value};
use crate::values::dict_value::DictValue;

const OPERATOR_NAME: &str = "=";

pub fn assign(left: &mut Element, right: &Element) -> OperationResult {
    if left.modifier.constant {
        return Err(Signal::constant_operation_error(OPERATOR_NAME));
    }
    if left.modifier.not_nullable && right.value.is_null() {
        return Err(Signal::not_nullable_operation_error());
    }

    let result = match &mut left.value {
        Value::Null => {
            left.value = right.value.clone();
            Some(left.clone())
        },
        Value::Integer(value) => assign_integer(value, &right.value),
        Value::UnsignedInteger(value) => assign_unsigned_integer(value, &right.value),
        Value::Float(value) => assign_float(value, &right.value),
        Value::Boolean(value) => assign_boolean(value, &right.value),
        Value::Character(value) => assign_character(value, &right.value),
        Value::String(value) => assign_string(value, &right.value),
        Value::Error(value) => assign_error(value, &right.value),
        Value::Type(value) => assign_type(value, &right.value),
        Value::Reference(value) => assign_reference(value, &right.value),
        Value::List(value) => assign_list(value, &right.value),
        Value::Dict(value) => assign_dict(value, &right.value),
        Value::Function(value) => assign_function(value, &right.value),
        Value::Struct(value) => assign_struct(value, &right.value),
        Value::Set(value) => assign_set(value, &right.value),
    };

    match result {
        Some(element) => Ok(element),
        None => Err(Signal::binary_operation_error(OPERATOR_NAME, left, right)),
    }
}

/// `assign` with a value that is moved instead of being copied, when nothing uses the result.
#[inline]
pub fn assign_owned(left: &mut Element, right: Element) -> Result<(), Signal> {
    if !left.modifier.constant {
        let is_moved = match (&left.value, &right.value) {
            (Value::Integer(_), Value::Integer(Some(_)))
            | (Value::UnsignedInteger(_), Value::UnsignedInteger(Some(_)))
            | (Value::Float(_), Value::Float(Some(_)))
            | (Value::Boolean(_), Value::Boolean(Some(_)))
            | (Value::Character(_), Value::Character(Some(_)))
            | (Value::String(_), Value::String(Some(_))) => true,
            (Value::List(to), Value::List(from)) => from.items.is_some() && to.r#type.can_collect(&from.r#type),
            (Value::Set(to), Value::Set(from)) => from.items.is_some() && to.r#type.can_collect(&from.r#type),
            (Value::Dict(to), Value::Dict(from)) => {
                from.entries.is_some()
                    && to.key_type.can_collect(&from.key_type)
                    && to.value_type.can_collect(&from.value_type)
            }
            (Value::Struct(to), Value::Struct(from)) => from.fields.is_some() && to.name == from.name,
            _ => false,
        };
        if is_moved {
            left.value = right.value;
            return Ok(());
        }
    }
    assign(left, &right).map(|_| ())
}

fn assign_integer(left: &mut Option<i64>, right: &Value) -> Option<Element> {
    *left = match right {
        Value::Null => None,
        Value::Integer(value) => *value,
        Value::UnsignedInteger(value) => value.map(|x| x as i64),
        Value::Float(value) => value.map(|x| x as i64),
        Value::Boolean(value) => value.map(i64::from),
        Value::Character(value) => value.map(i64::from),
        _ => return None,
    };
    Some(Element::init(Value::Integer(*left)))
}

fn assign_unsigned_integer(left: &mut Option<u64>, right: &Value) -> Option<Element> {
    *left = match right {
        Value::Null => None,
        Value::Integer(value) => value.map(|x| x as u64),
        Value::UnsignedInteger(value) => *value,
        Value::Float(value) => value.map(|x| x as u64),
        Value::Boolean(value) => value.map(u64::from),
        Value::Character(value) => value.map(u64::from),
        _ => return None,
    };
    Some(Element::init(Value::UnsignedInteger(*left)))
}

fn assign_float(left: &mut Option<f64>, right: &Value) -> Option<Element> {
    *left = match right {
        Value::Null => None,
        Value::Integer(value) => value.map(|x| x as f64),
        Value::UnsignedInteger(value) => value.map(|x| x as f64),
        Value::Float(value) => *value,
        Value::Boolean(value) => value.map(|x| f64::from(u8::from(x))),
        Value::Character(value) => value.map(f64::from),
        _ => return None,
    };
    Some(Element::init(Value::Float(*left)))
}

fn assign_boolean(left: &mut Option<bool>, right: &Value) -> Option<Element> {
    *left = match right {
        Value::Null => None,
        Value::Integer(value) => value.map(|x| x != 0),
        Value::UnsignedInteger(value) => value.map(|x| x != 0),
        Value::Float(value) => value.map(|x| x != 0.0),
        Value::Boolean(value) => *value,
        Value::Character(value) => value.map(|x| x != 0),
        _ => return None,
    };
    Some(Element::init(Value::Boolean(*left)))
}

fn assign_character(left: &mut Option<u32>, right: &Value) -> Option<Element> {
    *left = match right {
        Value::Null => None,
        Value::Integer(value) => value.map(|x| x as u32),
        Value::UnsignedInteger(value) => value.map(|x| x as u32),
        Value::Float(value) => value.map(|x| x as u32),
        Value::Boolean(value) => value.map(u32::from),
        Value::Character(value) => *value,
        _ => return None,
    };
    Some(Element::init(Value::Character(*left)))
}

fn assign_string(left: &mut Option<Text>, right: &Value) -> Option<Element> {
    match right {
        Value::Null => *left = None,
        Value::String(value) => *left = value.clone(),
        _ => return None,
    }
    Some(Element::init(Value::String(left.clone())))
}

fn assign_error(left: &mut Box<ErrorValue>, right: &Value) -> Option<Element> {
    match right {
        Value::Null => **left = ErrorValue::empty_null(),
        Value::Error(value) => **left = (**value).clone(),
        _ => return None,
    }
    Some(Element::init(Value::Error(left.clone())))
}

fn assign_type(left: &mut Box<TypeValue>, right: &Value) -> Option<Element> {
    match right {
        Value::Type(value) => **left = (**value).clone(),
        _ => return None,
    }
    Some(Element::init(Value::Type(left.clone())))
}

fn assign_reference(left: &mut Box<ReferenceValue>, right: &Value) -> Option<Element> {
    match right {
        Value::Null => {
            left.index = None;
            left.path.clear();
        }
        Value::Reference(value) => {
            if !left.r#type.can_collect(&value.r#type) {
                return None;
            }
            left.index = value.index;
            left.path = value.path.clone();
        }
        _ => return None,
    }
    Some(Element::init(Value::Reference(left.clone())))
}

fn assign_list(left: &mut Box<ListValue>, right: &Value) -> Option<Element> {
    match right {
        Value::Null => left.items = None,
        Value::List(value) => {
            if !left.r#type.can_collect(&value.r#type) {
                return None;
            }
            **left = (**value).clone();
        }
        _ => return None,
    }
    Some(Element::init(Value::List(left.clone())))
}

fn assign_set(left: &mut Box<SetValue>, right: &Value) -> Option<Element> {
    match right {
        Value::Null => left.items = None,
        Value::Set(value) => {
            if !left.r#type.can_collect(&value.r#type) {
                return None;
            }
            **left = (**value).clone();
        }
        _ => return None,
    }
    Some(Element::init(Value::Set(left.clone())))
}

fn assign_dict(left: &mut Box<DictValue>, right: &Value) -> Option<Element> {
    match right {
        Value::Null => left.entries = None,
        Value::Dict(value) => {
            if !left.key_type.can_collect(&value.key_type) || !left.value_type.can_collect(&value.value_type) {
                return None;
            }

            **left = (**value).clone();
        }

        _ => return None,
    }

    Some(Element::init(Value::Dict(left.clone())))
}

/// Only an instance of the same structure (or `null`) replaces an instance.
fn assign_struct(left: &mut Box<StructValue>, right: &Value) -> Option<Element> {
    match right {
        Value::Null => left.fields = None,
        Value::Struct(value) if value.name == left.name => **left = (**value).clone(),
        _ => return None,
    }
    Some(Element::init(Value::Struct(left.clone())))
}

fn assign_function(left: &mut Box<FunctionValue>, right: &Value) -> Option<Element> {
    match right {
        Value::Null => left.address = None,
        Value::Function(value) => {
            if !left.r#type.can_collect(&value.r#type) {
                return None;
            }
            left.address = value.address;
        }
        _ => return None,
    }
    Some(Element::init(Value::Function(left.clone())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecodes::TypeBytecode;
    use crate::results::ElementModifier;

    #[test]
    fn a_moved_value_is_assigned_like_a_copied_one() {
        let list = |items: Option<Vec<Value>>, kind| Value::List(Box::new(ListValue { items, r#type: TypeValue::new(kind, false) }));
        let values = [
            Value::Null,
            Value::Integer(Some(-3)),
            Value::Integer(None),
            Value::UnsignedInteger(Some(7)),
            Value::Float(Some(1.5)),
            Value::Boolean(Some(true)),
            Value::Character(Some(65)),
            Value::string("text"),
            Value::String(None),
            list(Some(vec![Value::Integer(Some(1))]), TypeBytecode::Int),
            list(None, TypeBytecode::Int),
            list(Some(vec![Value::string("a")]), TypeBytecode::String),
        ];
        for left in &values {
            for right in &values {
                for (not_nullable, constant) in [(false, false), (true, false), (false, true)] {
                    let mut copied = Element { value: left.clone(), modifier: ElementModifier { not_nullable, constant } };
                    let mut moved = copied.clone();
                    let expected = assign(&mut copied, &Element::init(right.clone())).map(|_| ());
                    assert_eq!(assign_owned(&mut moved, Element::init(right.clone())), expected, "{left:?} = {right:?}");
                    assert_eq!(moved, copied, "{left:?} = {right:?}");
                }
            }
        }
    }
}
