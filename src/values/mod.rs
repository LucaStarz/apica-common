pub mod error_value;
pub mod list_value;
pub mod reference_value;
pub mod type_value;
pub mod dict_value;

pub use error_value::ErrorValue;
pub use list_value::ListValue;
pub use reference_value::ReferenceValue;
pub use type_value::TypeValue;

use crate::bytecodes::TypeBytecode;
use crate::values::dict_value::DictValue;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Integer(Option<i64>),
    UnsignedInteger(Option<u64>),
    Float(Option<f64>),
    Boolean(Option<bool>),
    Character(Option<u32>),
    String(Option<Box<str>>),
    Error(Box<ErrorValue>),
    Type(Box<TypeValue>),
    Reference(Box<ReferenceValue>),
    List(Box<ListValue>),
    Dict(Box<DictValue>),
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
        }
    }

    #[inline]
    pub fn string(s: impl Into<Box<str>>) -> Self {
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
    fn value_is_null_checks() {
        assert!(Value::Null.is_null());
        assert!(Value::Integer(None).is_null());
        assert!(!Value::Integer(Some(0)).is_null());
        assert!(Value::String(None).is_null());
        assert!(!Value::string("").is_null());
    }
}