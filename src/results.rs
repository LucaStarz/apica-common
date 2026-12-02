use crate::values::{ErrorValue, TypeValue, Value};
use crate::constants::errors;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ElementModifier {
    pub not_nullable: bool,
    pub constant: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub modifier: ElementModifier,
    pub value: Value,
}

impl Element {
    #[inline]
    pub fn init(value: Value) -> Self {
        Self {
            modifier: ElementModifier::default(),
            value,
        }
    }

    #[inline]
    pub fn with_modifier(value: Value, modifier: ElementModifier) -> Self {
        Self { modifier, value }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SignalModifier {
    pub is_error: bool,
    pub is_return: bool,
    pub is_break: bool,
    pub is_continue: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Signal {
    pub modifier: SignalModifier,
    pub value: Value,
}

impl Signal {
    #[inline]
    pub fn error(name: impl Into<String>, details: impl Into<String>) -> Self {
        Self {
            modifier: SignalModifier {
                is_error: true,
                ..Default::default()
            },
            value: Value::Error(Box::new(ErrorValue::new(name, details))),
        }
    }

    pub fn null_operation_error(op: &str) -> Self {
        Self::error(
            errors::NULL_OPERATION_ERROR,
            format!("Cannot apply operator `{op}` on a null value"),
        )
    }

    pub fn null_method_error(method: &str) -> Self {
        Self::error(
            errors::NULL_METHOD_ERROR,
            format!("Cannot call method `{method}` on a null value"),
        )
    }

    pub fn binary_operation_error(op: &str, _left: &Element, _right: &Element) -> Self {
        Self::error(
            errors::BINARY_OPERATION_ERROR,
            format!("Unsupported operand types for binary operator `{op}`"),
        )
    }

    pub fn unary_operation_error(op: &str, _operand: &Element) -> Self {
        Self::error(
            errors::UNARY_OPERATION_ERROR,
            format!("Unsupported operand type for unary operator `{op}`"),
        )
    }

    pub fn zero_division_operation_error() -> Self {
        Self::error(errors::ZERO_DIVISION_ERROR, "Division or modulo by zero")
    }

    pub fn negative_right_operand_error() -> Self {
        Self::error(
            errors::NEGATIVE_OPERAND_ERROR,
            "Right operand cannot be negative for this operation",
        )
    }

    pub fn not_nullable_operation_error() -> Self {
        Self::error(
            errors::NULLABILITY_ERROR,
            "Cannot assign null to a non-nullable variable",
        )
    }

    pub fn constant_operation_error(op: &str) -> Self {
        Self::error(
            errors::CONSTANT_MUTATION_ERROR,
            format!("Cannot mutate a constant value with `{op}`"),
        )
    }

    pub fn conversion_operation_error(_left: &Element, target: &TypeValue) -> Self {
        Self::error(
            errors::CONVERSION_ERROR,
            format!(
                "Cannot convert value to target type {}",
                crate::operations::repr_type(target)
            ),
        )
    }
}

pub type OperationResult = Result<Element, Signal>;