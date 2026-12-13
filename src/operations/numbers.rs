//! The operators on two numbers, without building any value: the same results as `add`,
//! `less_than`…, for the instructions that the virtual machine runs the most.

use crate::bytecodes::ApicaBytecode;
use crate::values::Value;
use std::cmp::Ordering;

/// A number that is not null.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Number {
    Int(i64),
    Uint(u64),
    Float(f64),
}

/// What an operator gives from two numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NumberResult {
    Number(Number),
    Truth(bool),
}

impl Number {
    #[inline(always)]
    pub const fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::Integer(Some(v)) => Some(Self::Int(*v)),
            Value::UnsignedInteger(Some(v)) => Some(Self::Uint(*v)),
            Value::Float(Some(v)) => Some(Self::Float(*v)),
            _ => None,
        }
    }

    #[inline(always)]
    const fn as_f64(self) -> f64 {
        match self {
            Self::Int(v) => v as f64,
            Self::Uint(v) => v as f64,
            Self::Float(v) => v,
        }
    }

    /// Order of two numbers, `None` with a `NaN`.
    #[inline(always)]
    fn compare(self, other: Self) -> Option<Ordering> {
        match (self, other) {
            (Self::Int(l), Self::Int(r)) => Some(l.cmp(&r)),
            (Self::Uint(l), Self::Uint(r)) => Some(l.cmp(&r)),
            (Self::Int(l), Self::Uint(r)) => Some(if l < 0 { Ordering::Less } else { (l as u64).cmp(&r) }),
            (Self::Uint(l), Self::Int(r)) => Some(if r < 0 { Ordering::Greater } else { l.cmp(&(r as u64)) }),
            _ => self.as_f64().partial_cmp(&other.as_f64()),
        }
    }
}

impl From<Number> for Value {
    #[inline(always)]
    fn from(number: Number) -> Self {
        match number {
            Number::Int(v) => Self::Integer(Some(v)),
            Number::Uint(v) => Self::UnsignedInteger(Some(v)),
            Number::Float(v) => Self::Float(Some(v)),
        }
    }
}

impl From<NumberResult> for Value {
    #[inline(always)]
    fn from(result: NumberResult) -> Self {
        match result {
            NumberResult::Number(number) => number.into(),
            NumberResult::Truth(truth) => Self::Boolean(Some(truth)),
        }
    }
}

/// Runs the operator named by its opcode. `None` when the operator is not one of the usual ones
/// or when it fails (a division by zero, a `NaN`): `binary` then gives the result or the error.
#[inline(always)]
pub fn calculate(operator: ApicaBytecode, left: Number, right: Number) -> Option<NumberResult> {
    use ApicaBytecode as A;
    use Number as N;
    let compare = |test: fn(Ordering) -> bool| left.compare(right).map(|order| NumberResult::Truth(test(order)));
    let result = match operator {
        A::LessThan => return compare(Ordering::is_lt),
        A::LessOrEquals => return compare(Ordering::is_le),
        A::GreaterThan => return compare(Ordering::is_gt),
        A::GreaterOrEquals => return compare(Ordering::is_ge),
        A::Equals => return compare(Ordering::is_eq),
        A::NotEquals => return compare(Ordering::is_ne),
        _ => match (left, right) {
            (N::Uint(l), N::Uint(r)) => match operator {
                A::Add => N::Uint(l.wrapping_add(r)),
                A::Subtract => N::Uint(l.wrapping_sub(r)),
                A::Multiply => N::Uint(l.wrapping_mul(r)),
                A::Modulo if r != 0 => N::Uint(l % r),
                _ => return None,
            },
            (N::Float(_), _) | (_, N::Float(_)) => {
                let (l, r) = (left.as_f64(), right.as_f64());
                match operator {
                    A::Add => N::Float(l + r),
                    A::Subtract => N::Float(l - r),
                    A::Multiply => N::Float(l * r),
                    A::Divide if r != 0.0 => N::Float(l / r),
                    _ => return None,
                }
            }
            (N::Int(_) | N::Uint(_), N::Int(_) | N::Uint(_)) => {
                let as_i64 = |number| match number {
                    N::Int(v) => v,
                    N::Uint(v) => v as i64,
                    N::Float(v) => v as i64,
                };
                let (l, r) = (as_i64(left), as_i64(right));
                match operator {
                    A::Add => N::Int(l.wrapping_add(r)),
                    A::Subtract => N::Int(l.wrapping_sub(r)),
                    A::Multiply => N::Int(l.wrapping_mul(r)),
                    A::Modulo if r != 0 => N::Int(l.wrapping_rem(r)),
                    _ => return None,
                }
            }
        },
    };
    Some(NumberResult::Number(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::binary;
    use crate::results::Element;

    #[test]
    fn numbers_give_the_same_results_as_values() {
        use ApicaBytecode as A;
        let numbers = [
            Number::Int(0),
            Number::Int(7),
            Number::Int(-3),
            Number::Int(i64::MIN),
            Number::Int(i64::MAX),
            Number::Uint(0),
            Number::Uint(3),
            Number::Uint(u64::MAX),
            Number::Float(0.0),
            Number::Float(-2.5),
            Number::Float(1e300),
        ];
        let operators = [
            A::Add,
            A::Subtract,
            A::Multiply,
            A::Divide,
            A::Modulo,
            A::Equals,
            A::NotEquals,
            A::LessThan,
            A::LessOrEquals,
            A::GreaterThan,
            A::GreaterOrEquals,
            A::BitwiseAnd,
        ];
        let mut computed = 0;
        for operator in operators {
            for left in numbers {
                for right in numbers {
                    let Some(result) = calculate(operator, left, right) else {
                        continue;
                    };
                    let expected = binary(operator, &Element::init(left.into()), &Element::init(right.into()));
                    let expected = expected.and_then(Result::ok).map(|element| element.value);
                    assert_eq!(Some(Value::from(result)), expected, "{left:?} {operator:?} {right:?}");
                    computed += 1;
                }
            }
        }
        assert!(computed > 1000);
    }

    #[test]
    fn failures_are_left_to_the_values() {
        use ApicaBytecode as A;
        assert_eq!(calculate(A::Modulo, Number::Int(1), Number::Uint(0)), None);
        assert_eq!(calculate(A::Divide, Number::Float(1.0), Number::Int(0)), None);
        assert_eq!(calculate(A::LessThan, Number::Float(f64::NAN), Number::Int(0)), None);
        assert_eq!(calculate(A::Equals, Number::Float(f64::NAN), Number::Float(f64::NAN)), None);
    }
}
