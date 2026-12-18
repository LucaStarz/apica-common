mod common;
pub mod assign;
pub mod convert;
pub mod repr;
pub mod add;
pub mod subtract;
pub mod multiply;
pub mod divide;
pub mod modulo;
pub mod bitwise_and;
pub mod bitwise_or;
pub mod bitwise_xor;
pub mod bitwise_not;
pub mod left_shift;
pub mod right_shift;
pub mod equals;
pub mod not_equals;
pub mod less_than;
pub mod less_or_equals;
pub mod greater_than;
pub mod greater_or_equals;
pub mod logical_not;
pub mod logical_and;
pub mod logical_or;
pub mod left_increment;
pub mod right_increment;
pub mod left_decrement;
pub mod right_decrement;
pub mod index;
pub mod data;
pub mod functions;
pub mod geometry;
pub mod methods;
pub mod numbers;
pub mod read_methods;
pub mod serialize;

use crate::bytecodes::ApicaBytecode;
use crate::results::{Element, OperationResult};

pub use assign::{assign, assign_owned};
pub use convert::convert;
pub use repr::{repr, repr_error, repr_list, repr_type, repr_value};
pub use add::add;
pub use subtract::subtract;
pub use multiply::multiply;
pub use divide::divide;
pub use modulo::modulo;
pub use bitwise_and::bitwise_and;
pub use bitwise_or::bitwise_or;
pub use bitwise_xor::bitwise_xor;
pub use bitwise_not::bitwise_not;
pub use left_shift::left_shift;
pub use right_shift::right_shift;
pub use equals::equals;
pub use not_equals::not_equals;
pub use less_than::less_than;
pub use less_or_equals::less_or_equals;
pub use greater_than::greater_than;
pub use greater_or_equals::greater_or_equals;
pub use logical_not::logical_not;
pub use logical_and::logical_and;
pub use logical_or::logical_or;
pub use left_increment::left_increment;
pub use right_increment::right_increment;
pub use left_decrement::left_decrement;
pub use right_decrement::right_decrement;
pub use index::{element, element_mut, element_step, index, index_assign};
pub use serialize::{deserialize, serialize};

use crate::values::Value;

#[inline]
pub fn negate(operand: &Element) -> OperationResult {
    let zero = Element::init(Value::Integer(Some(0)));
    subtract(&zero, operand)
}


/// Runs the binary operator named by its opcode (`Add`, `LessThan`, `IndexAccess`…); `None`
/// when `operator` is not one of those that `ApicaBytecode::Operation` runs.
#[inline]
pub fn binary(operator: ApicaBytecode, left: &Element, right: &Element) -> Option<OperationResult> {
    use ApicaBytecode as A;
    Some(match operator {
        A::Add => add(left, right),
        A::Subtract => subtract(left, right),
        A::Multiply => multiply(left, right),
        A::Divide => divide(left, right),
        A::Modulo => modulo(left, right),
        A::LeftShift => left_shift(left, right),
        A::RightShift => right_shift(left, right),
        A::BitwiseAnd => bitwise_and(left, right),
        A::BitwiseOr => bitwise_or(left, right),
        A::BitwiseXor => bitwise_xor(left, right),
        A::Equals => equals(left, right),
        A::NotEquals => not_equals(left, right),
        A::LessThan => less_than(left, right),
        A::LessOrEquals => less_or_equals(left, right),
        A::GreaterThan => greater_than(left, right),
        A::GreaterOrEquals => greater_or_equals(left, right),
        A::IndexAccess => index(left, right),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecodes::TypeBytecode;
    use crate::results::{Element, ElementModifier};
    use crate::values::{ListValue, TypeValue, Value};

    #[test]
    fn add_promotions_and_string_concat() {
        let i10 = Element::init(Value::Integer(Some(10)));
        let u5 = Element::init(Value::UnsignedInteger(Some(5)));
        let f2_5 = Element::init(Value::Float(Some(2.5)));
        let b_true = Element::init(Value::Boolean(Some(true)));
        let c_a = Element::init(Value::Character(Some(65)));
        let s_hi = Element::init(Value::string("Hello, "));

        assert_eq!(add(&i10, &u5).unwrap().value, Value::Integer(Some(15)));
        assert_eq!(add(&i10, &f2_5).unwrap().value, Value::Float(Some(12.5)));
        assert_eq!(
            add(&b_true, &b_true).unwrap().value,
            Value::UnsignedInteger(Some(2))
        );
        assert_eq!(
            add(&b_true, &c_a).unwrap().value,
            Value::Character(Some(66))
        );
        assert_eq!(
            add(&s_hi, &i10).unwrap().value,
            Value::string("Hello, 10")
        );

        let null_int = Element::init(Value::Integer(None));
        assert!(add(&null_int, &i10).is_err());
    }

    #[test]
    fn convert_changes_the_numbers_of_a_collection() {
        let int = TypeValue::new(TypeBytecode::Int, false);
        let float = TypeValue::new(TypeBytecode::Float, false);
        let list = |r#type: &TypeValue, items| {
            Value::List(Box::new(ListValue { items: Some(items), r#type: r#type.clone() }))
        };
        let list_of = |r#type: &TypeValue| TypeValue::with_contained(TypeBytecode::List, false, vec![r#type.clone()]);

        let ints = list(&int, vec![Value::Integer(Some(3))]);
        let floats = list(&float, vec![Value::Float(Some(3.0))]);
        let converted = convert(&Element::init(ints.clone()), &list_of(&float), false).unwrap();
        // Numbers of different kinds can be equal: the representations are compared.
        assert_eq!(format!("{:?}", converted.value), format!("{floats:?}"));

        let nested = list(&list_of(&int), vec![ints]);
        let converted = convert(&Element::init(nested), &list_of(&list_of(&float)), false).unwrap();
        assert_eq!(format!("{:?}", converted.value), format!("{:?}", list(&list_of(&float), vec![floats])));
    }

    #[test]
    fn divide_and_shifts_edge_cases() {
        let i20 = Element::init(Value::Integer(Some(20)));
        let zero = Element::init(Value::Integer(Some(0)));
        let neg1 = Element::init(Value::Integer(Some(-1)));
        let s64 = Element::init(Value::Integer(Some(64)));

        assert!(divide(&i20, &zero).is_err());
        assert!(left_shift(&i20, &neg1).is_err());
        assert_eq!(
            left_shift(&i20, &s64).unwrap().value,
            Value::Integer(Some(0))
        );
    }

    #[test]
    fn equals_cross_type_and_lists() {
        let i42 = Element::init(Value::Integer(Some(42)));
        let f42 = Element::init(Value::Float(Some(42.0)));
        let c42 = Element::init(Value::Character(Some(42)));
        let neg5 = Element::init(Value::Integer(Some(-5)));
        let u5 = Element::init(Value::UnsignedInteger(Some(5)));

        assert_eq!(equals(&i42, &f42).unwrap().value, Value::Boolean(Some(true)));
        assert_eq!(equals(&i42, &c42).unwrap().value, Value::Boolean(Some(true)));
        assert_eq!(
            equals(&neg5, &u5).unwrap().value,
            Value::Boolean(Some(false))
        );
    }

    #[test]
    fn assign_and_convert_nested_lists() {
        let mut left = Element::with_modifier(
            Value::Integer(Some(10)),
            ElementModifier {
                not_nullable: true,
                constant: false,
            },
        );
        let null_el = Element::init(Value::Null);
        assert!(assign(&mut left, &null_el).is_err());

        let inner_list = ListValue {
            items: Some(vec![Value::Integer(Some(10)), Value::Integer(Some(20))]),
            r#type: TypeValue::new(TypeBytecode::Int, false),
        };
        let outer_list = ListValue {
            items: Some(vec![Value::List(Box::new(inner_list))]),
            r#type: TypeValue::with_contained(
                TypeBytecode::List,
                false,
                vec![TypeValue::new(TypeBytecode::Int, false)],
            ),
        };
        let src = Element::init(Value::List(Box::new(outer_list)));

        let target = TypeValue::with_contained(
            TypeBytecode::List,
            false,
            vec![TypeValue::with_contained(
                TypeBytecode::List,
                false,
                vec![TypeValue::new(TypeBytecode::String, false)],
            )],
        );

        assert!(convert(&src, &target, true).is_err());
        let converted = convert(&src, &target, false).unwrap();
        assert_eq!(repr(&converted), "[[10, 20]]");
    }
}