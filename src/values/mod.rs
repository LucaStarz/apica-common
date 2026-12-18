pub mod error_value;
pub mod list_value;
pub mod reference_value;
pub mod type_value;
pub mod dict_value;
pub mod function_value;
pub mod struct_value;
pub mod set_value;

pub use error_value::ErrorValue;
pub use list_value::ListValue;
pub use reference_value::{ReferenceStep, ReferenceValue};
pub use type_value::{BUILTIN_TYPE_NAME, HandleType, TypeValue};
pub use function_value::FunctionValue;
pub use struct_value::StructValue;
pub use set_value::SetValue;

use crate::bytecodes::TypeBytecode;
use crate::values::dict_value::DictValue;

/// A text shared by the values that hold it: copying a value does not copy the text.
pub type Text = std::rc::Rc<str>;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Integer(Option<i64>),
    UnsignedInteger(Option<u64>),
    Float(Option<f64>),
    Boolean(Option<bool>),
    Character(Option<u32>),
    String(Option<Text>),
    Error(Box<ErrorValue>),
    Type(Box<TypeValue>),
    Reference(Box<ReferenceValue>),
    List(Box<ListValue>),
    Dict(Box<DictValue>),
    Function(Box<FunctionValue>),
    Struct(Box<StructValue>),
    Set(Box<SetValue>),
}

impl Value {
    #[inline]
    pub fn is_null(&self) -> bool {
        match self {
            Self::Null => true,
            Self::Integer(value) => value.is_none(),
            Self::UnsignedInteger(value) => value.is_none(),
            Self::Float(value) => value.is_none(),
            Self::Boolean(value) => value.is_none(),
            Self::Character(value) => value.is_none(),
            Self::String(value) => value.is_none(),
            Self::Error(value) => value.name.is_none(),
            Self::Type(value) => value.kind == TypeBytecode::Null,
            Self::Reference(value) => value.index.is_none(),
            Self::List(value) => value.items.is_none(),
            Self::Dict(value) => value.entries.is_none(),
            Self::Function(value) => value.address.is_none(),
            Self::Struct(value) => value.fields.is_none(),
            Self::Set(value) => value.items.is_none(),
        }
    }

    #[inline]
    pub fn string(s: impl Into<Text>) -> Self {
        Self::String(Some(s.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_value_can_collect_rules() {
        let nullable_int = TypeValue::new(TypeBytecode::Int, true);
        let strict_int = TypeValue::new(TypeBytecode::Int, false);
        let null_type = TypeValue::new(TypeBytecode::Null, true);
        let any_type = TypeValue::new(TypeBytecode::Any, true);

        assert!(nullable_int.can_collect(&strict_int));
        assert!(nullable_int.can_collect(&null_type));

        assert!(strict_int.can_collect(&nullable_int));
        assert!(!strict_int.can_collect(&null_type));

        assert!(any_type.can_collect(&strict_int));
        assert!(any_type.can_collect(&null_type));

        assert_eq!(format!("{strict_int}"), "int!");
        assert_eq!(crate::operations::repr_type(&strict_int), "<int!>");
        assert_eq!(format!("{nullable_int}"), "int");
    }

    #[test]
    fn function_type_can_collect_rules() {
        let t = |kind, nullable| TypeValue::new(kind, nullable);
        let func = |nullable, contained| {
            TypeValue::with_contained(TypeBytecode::Function, nullable, contained)
        };
        let int_to_int = func(false, vec![t(TypeBytecode::Int, false), t(TypeBytecode::Int, false)]);
        let any_to_any = func(true, vec![t(TypeBytecode::Any, true), t(TypeBytecode::Any, true)]);
        let void_of_int = func(true, vec![t(TypeBytecode::Null, true), t(TypeBytecode::Int, false)]);
        let int_of_nullable_int =
            func(false, vec![t(TypeBytecode::Int, false), t(TypeBytecode::Int, true)]);
        let two_params = func(
            false,
            vec![t(TypeBytecode::Int, false), t(TypeBytecode::Int, false), t(TypeBytecode::Int, false)],
        );

        assert!(any_to_any.can_collect(&int_to_int));
        // A `function<null, …>` ignores the returned value.
        assert!(void_of_int.can_collect(&int_to_int));
        // Parameters are contravariant: a `function<int!, float>` would receive floats,
        // which a function taking `int` cannot collect.
        let int_of_float = func(false, vec![t(TypeBytecode::Int, false), t(TypeBytecode::Float, true)]);
        let float_to_int = func(false, vec![t(TypeBytecode::Int, false), t(TypeBytecode::Float, false)]);
        assert!(float_to_int.can_collect(&int_of_float));
        assert!(int_of_float.can_collect(&float_to_int));
        assert!(!int_of_float.can_collect(&int_of_nullable_int));
        assert!(int_to_int.can_collect(&float_to_int));
        assert!(!int_to_int.can_collect(&two_params));
        assert!(!int_to_int.can_collect(&TypeValue::new(TypeBytecode::Null, true)));
        assert!(void_of_int.can_collect(&TypeValue::new(TypeBytecode::Null, true)));

        assert_eq!(format!("{int_to_int}"), "function<int!, int!>!");
        assert_eq!(format!("{void_of_int}"), "function<null, int!>");
    }

    #[test]
    fn enumeration_types_only_collect_their_own_values() {
        let color = TypeValue::enumeration("Color", false);
        let other = TypeValue::enumeration("Other", false);
        let uint = TypeValue::new(TypeBytecode::UnsignedInt, false);
        let int = TypeValue::new(TypeBytecode::Int, false);

        assert!(color.can_collect(&color));
        assert!(!color.can_collect(&other));
        assert!(!color.can_collect(&uint));
        assert!(uint.can_collect(&color));
        assert!(int.can_collect(&color));
        assert!(TypeValue::enumeration("Color", true).can_collect(&TypeValue::new(TypeBytecode::Null, true)));
        assert_eq!(format!("{color}"), "enum<Color>!");
        assert_eq!(format!("{}", TypeValue::enumeration("APICA::Key", true)), "enum<APICA::Key>");
    }

    #[test]
    fn handle_types_only_collect_their_own_kind() {
        let font = TypeValue::handle(HandleType::Font, false);
        let sound = TypeValue::handle(HandleType::Sound, false);
        let uint = TypeValue::new(TypeBytecode::UnsignedInt, false);
        assert!(font.can_collect(&font));
        assert!(!font.can_collect(&sound));
        assert!(!font.can_collect(&uint));
        assert!(uint.can_collect(&font));
        assert!(TypeValue::handle(HandleType::File, true).can_collect(&TypeValue::new(TypeBytecode::Null, true)));
        assert_eq!(format!("{font}"), "builtin<font>!");
        assert_eq!(format!("{}", TypeValue::handle(HandleType::Spritesheet, true)), "builtin<spritesheet>");
        assert_eq!(font.clone().without_nominal(), uint);
        assert_eq!(HandleType::from_name("file"), Some(HandleType::File));
        assert_eq!(HandleType::from_name("uint"), None);
    }

    #[test]
    fn value_is_null_checks() {
        assert!(Value::Null.is_null());
        assert!(Value::Integer(None).is_null());
        assert!(!Value::Integer(Some(0)).is_null());
        assert!(Value::String(None).is_null());
        assert!(!Value::string("").is_null());

        let signature = TypeValue::with_contained(
            TypeBytecode::Function,
            false,
            vec![TypeValue::new(TypeBytecode::Null, true)],
        );
        assert!(Value::Function(Box::new(FunctionValue { address: None, r#type: signature.clone() })).is_null());
        assert!(!Value::Function(Box::new(FunctionValue { address: Some(8), r#type: signature })).is_null());
    }

    #[test]
    fn struct_types_and_values() {
        let vector = TypeValue::structure("Vector2", false);
        let other = TypeValue::structure("Other", false);
        assert!(vector.can_collect(&vector));
        assert!(!vector.can_collect(&other));
        assert!(!vector.can_collect(&TypeValue::new(TypeBytecode::Null, true)));
        assert!(TypeValue::structure("Vector2", true).can_collect(&TypeValue::new(TypeBytecode::Null, true)));
        assert!(TypeValue::new(TypeBytecode::Any, true).can_collect(&vector));
        assert_eq!(format!("{vector}"), "struct<Vector2>!");

        let make = |x: u64, y: u64| {
            crate::results::Element::init(Value::Struct(Box::new(StructValue {
                name: "src/maths::Vector2".into(),
                fields: Some(vec![
                    ("x".into(), Value::UnsignedInteger(Some(x))),
                    ("y".into(), Value::UnsignedInteger(Some(y))),
                ]),
            })))
        };
        let a = make(1, 2);
        assert_eq!(crate::operations::repr(&a), "Vector2 { x: 1, y: 2 }");
        let same = make(1, 2);
        let different = make(1, 3);
        let equal = |r| crate::operations::equals(&a, r).map(|e| e.value).ok();
        assert_eq!(equal(&same), Some(Value::Boolean(Some(true))));
        assert_eq!(equal(&different), Some(Value::Boolean(Some(false))));

        let own_type = TypeValue::structure("src/maths::Vector2", false);
        assert!(crate::operations::convert(&a, &own_type, false).is_ok());
        assert!(crate::operations::convert(&a, &vector, false).is_err());
        let null = crate::results::Element::init(Value::Null);
        let as_null = crate::operations::convert(&null, &TypeValue::structure("Vector2", true), false);
        assert!(as_null.is_ok_and(|e| e.value.is_null()));

        let mut target = make(0, 0);
        assert!(crate::operations::assign(&mut target, &make(5, 6)).is_ok());
        assert_eq!(crate::operations::repr(&target), "Vector2 { x: 5, y: 6 }");
        let empty = Value::Struct(Box::new(StructValue { name: "Empty".into(), fields: Some(Vec::new()) }));
        assert_eq!(crate::operations::repr_value(&empty), "Empty {}");
    }
}
