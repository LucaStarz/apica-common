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

    /// The number as an `int`, which an `uint` becomes.
    #[inline(always)]
    pub const fn as_int(self) -> Option<i64> {
        match self {
            Self::Int(v) => Some(v),
            Self::Uint(v) => Some(v as i64),
            Self::Float(_) => None,
        }
    }

    #[inline(always)]
    pub const fn as_uint(self) -> Option<u64> {
        match self {
            Self::Uint(v) => Some(v),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn as_f64(self) -> f64 {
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

/// Kind of number that a typed operator works on.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberKind {
    Int = 0,
    Uint = 1,
    Float = 2,
}

/// An operator on two numbers whose kinds are known when the program is compiled: `AddInt`,
/// `LessThanFloat`… The fused instructions take one instead of the opcode of an operator. It is
/// written `0x80 | kind << 4 | index of the operator`, which no opcode is.
///
/// - `Int`: both are `int`, or one is an `uint` that becomes an `int`, as in `a + 1`. The two
///   numbers of a comparison are `int`.
/// - `Uint`: both are `uint`.
/// - `Float`: one is a `float`, which the other becomes.
///
/// The values are still checked: numbers of other kinds give the result of the usual operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedOperator {
    pub kind: NumberKind,
    pub operator: ApicaBytecode,
}

const TYPED_OPERATORS: [ApicaBytecode; 11] = [
    ApicaBytecode::Add,
    ApicaBytecode::Subtract,
    ApicaBytecode::Multiply,
    ApicaBytecode::Divide,
    ApicaBytecode::Modulo,
    ApicaBytecode::LessThan,
    ApicaBytecode::LessOrEquals,
    ApicaBytecode::GreaterThan,
    ApicaBytecode::GreaterOrEquals,
    ApicaBytecode::Equals,
    ApicaBytecode::NotEquals,
];

impl TypedOperator {
    /// The typed operator for `left operator right`, `None` when there is none.
    pub fn find(operator: ApicaBytecode, left: NumberKind, right: NumberKind) -> Option<Self> {
        use NumberKind as K;
        let index = TYPED_OPERATORS.iter().position(|known| *known == operator)?;
        let is_comparison = index >= 5;
        let kind = match (left, right) {
            (K::Float, _) | (_, K::Float) => K::Float,
            (K::Uint, K::Uint) => K::Uint,
            (K::Int, K::Int) => K::Int,
            // The sign matters when an `int` is compared with an `uint`.
            (K::Int, K::Uint) | (K::Uint, K::Int) if is_comparison => return None,
            (K::Int, K::Uint) | (K::Uint, K::Int) => K::Int,
        };
        // `int / int` and `float % float` have rules of their own.
        let is_known = match operator {
            ApicaBytecode::Divide => kind == K::Float,
            ApicaBytecode::Modulo => kind != K::Float,
            _ => true,
        };
        is_known.then_some(Self { kind, operator })
    }

    pub fn to_u8(self) -> u8 {
        let index = TYPED_OPERATORS.iter().position(|known| *known == self.operator).unwrap_or_default();
        0x80 | (self.kind as u8) << 4 | index as u8
    }

    #[inline(always)]
    pub const fn is_typed(raw: u8) -> bool {
        raw & 0x80 != 0
    }

    /// Opcode of the usual operator that the operator `raw`, typed or not, stands for.
    #[inline]
    pub fn opcode(raw: u8) -> Option<ApicaBytecode> {
        if !Self::is_typed(raw) {
            return ApicaBytecode::from_u8(raw);
        }
        if raw >> 4 & 7 > NumberKind::Float as u8 {
            return None;
        }
        TYPED_OPERATORS.get(usize::from(raw & 0x0F)).copied()
    }

    /// The arithmetic typed operator `raw` on two `int`. `None` for another operator, or when the
    /// usual one has to give the result (see `calculate`).
    #[inline(always)]
    pub const fn int(raw: u8, left: i64, right: i64) -> Option<i64> {
        Some(match raw & 0x0F {
            0 => left.wrapping_add(right),
            1 => left.wrapping_sub(right),
            2 => left.wrapping_mul(right),
            4 if right != 0 => left.wrapping_rem(right),
            _ => return None,
        })
    }

    /// `int`, on two `uint`.
    #[inline(always)]
    pub const fn uint(raw: u8, left: u64, right: u64) -> Option<u64> {
        Some(match raw & 0x0F {
            0 => left.wrapping_add(right),
            1 => left.wrapping_sub(right),
            2 => left.wrapping_mul(right),
            4 if right != 0 => left % right,
            _ => return None,
        })
    }

    /// `int`, on two `float`.
    #[inline(always)]
    pub fn float(raw: u8, left: f64, right: f64) -> Option<f64> {
        Some(match raw & 0x0F {
            0 => left + right,
            1 => left - right,
            2 => left * right,
            3 if right != 0.0 => left / right,
            _ => return None,
        })
    }

    /// Whether the typed operator `raw` compares.
    #[inline(always)]
    pub const fn is_comparison(raw: u8) -> bool {
        raw & 0x0F >= 5
    }

    /// The typed comparison `raw` on two numbers of one kind. `None` for another operator, or with
    /// a `NaN`.
    #[inline(always)]
    pub fn compare<T: PartialOrd>(raw: u8, left: T, right: T) -> Option<bool> {
        let order = left.partial_cmp(&right)?;
        Some(match raw & 0x0F {
            5 => order.is_lt(),
            6 => order.is_le(),
            7 => order.is_gt(),
            8 => order.is_ge(),
            9 => order.is_eq(),
            10 => order.is_ne(),
            _ => return None,
        })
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
    fn typed_operators_give_the_same_results() {
        let numbers = [
            Number::Int(0), Number::Int(7), Number::Int(-3), Number::Int(i64::MIN), Number::Uint(0), Number::Uint(3),
            Number::Uint(u64::MAX), Number::Float(0.0), Number::Float(-2.5), Number::Float(f64::NAN),
        ];
        let kind = |number| match number {
            Number::Int(_) => NumberKind::Int,
            Number::Uint(_) => NumberKind::Uint,
            Number::Float(_) => NumberKind::Float,
        };
        let mut computed = 0;
        for operator in TYPED_OPERATORS {
            for left in numbers {
                for right in numbers {
                    let Some(typed) = TypedOperator::find(operator, kind(left), kind(right)) else {
                        continue;
                    };
                    let raw = typed.to_u8();
                    assert!(TypedOperator::is_typed(raw) && TypedOperator::opcode(raw) == Some(operator));
                    let result = if TypedOperator::is_comparison(raw) {
                        match typed.kind {
                            NumberKind::Int => TypedOperator::compare(raw, left.as_int(), right.as_int()),
                            NumberKind::Uint => TypedOperator::compare(raw, left.as_uint(), right.as_uint()),
                            NumberKind::Float => TypedOperator::compare(raw, left.as_f64(), right.as_f64()),
                        }
                        .map(NumberResult::Truth)
                    } else {
                        match typed.kind {
                            NumberKind::Int => left.as_int().zip(right.as_int()).and_then(|(l, r)| TypedOperator::int(raw, l, r)).map(Number::Int),
                            NumberKind::Uint => left.as_uint().zip(right.as_uint()).and_then(|(l, r)| TypedOperator::uint(raw, l, r)).map(Number::Uint),
                            NumberKind::Float => TypedOperator::float(raw, left.as_f64(), right.as_f64()).map(Number::Float),
                        }
                        .map(NumberResult::Number)
                    };
                    // As texts: `NaN` is not equal to itself.
                    let (result, expected) = (format!("{result:?}"), format!("{:?}", calculate(operator, left, right)));
                    assert_eq!(result, expected, "{left:?} {typed:?} {right:?}");
                    computed += 1;
                }
            }
        }
        assert!(computed > 500);
        assert_eq!(TypedOperator::opcode(0x8B), None);
        assert_eq!(TypedOperator::opcode(0xF0), None);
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
