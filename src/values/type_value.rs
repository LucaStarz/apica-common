use std::fmt;
use crate::bytecodes::TypeBytecode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeValue {
    pub kind: TypeBytecode,
    pub is_nullable: bool,
    pub contained: Vec<TypeValue>,
}

impl TypeValue {
    #[inline]
    pub fn new(kind: TypeBytecode, is_nullable: bool) -> Self {
        Self {
            kind,
            is_nullable,
            contained: Vec::new(),
        }
    }

    #[inline]
    pub fn with_contained(kind: TypeBytecode, is_nullable: bool, contained: Vec<TypeValue>) -> Self {
        Self {
            kind,
            is_nullable,
            contained,
        }
    }

    pub fn equals(&self, other: &Self) -> bool {
        self == other
    }

    pub fn can_collect(&self, other: &TypeValue) -> bool {
        if !self.is_nullable && other.kind == TypeBytecode::Null {
            return false;
        }
        if other.kind == TypeBytecode::Null {
            return true;
        }
        if self.kind == TypeBytecode::Any || other.kind == TypeBytecode::Any {
            return true;
        }

        let kinds_ok = match (self.kind, other.kind) {
            (a, b) if a == b => true,
            (TypeBytecode::Int, TypeBytecode::UnsignedInt) => true,
            (TypeBytecode::Float, TypeBytecode::Int | TypeBytecode::UnsignedInt) => true,
            _ => false,
        };

        if !kinds_ok || self.contained.len() != other.contained.len() {
            return false;
        }

        self.contained
            .iter()
            .zip(other.contained.iter())
            .all(|(expected, actual)| expected.can_collect(actual))
    }
}

impl fmt::Display for TypeValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.kind.repr())?;
        if !self.contained.is_empty() {
            write!(f, "<")?;
            for (i, sub) in self.contained.iter().enumerate() {
                if i > 0 {
                    write!(f, ", ")?;
                }
                write!(f, "{sub}")?;
            }
            write!(f, ">")?;
        }
        if !self.is_nullable
            && !matches!(self.kind, TypeBytecode::Null)
        {
            write!(f, "!")?;
        }
        Ok(())
    }
}