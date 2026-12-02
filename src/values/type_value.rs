use std::fmt;
use crate::bytecodes::TypeBytecode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeValue {
    pub kind: TypeBytecode,
    pub is_nullable: bool,
    pub contained: Vec<TypeValue>,
    /// Compile time only: name of the enumeration an `UnsignedInt` belongs to
    /// (`enum<Color>`). An enumeration value is a plain `uint` at runtime, so this name
    /// is never written to bytecode and is always `None` in the VM.
    pub enum_name: Option<Box<str>>,
    /// Name of the structure of a `Struct` type (`struct<Vector2>`). Unlike `enum_name`
    /// it is written to bytecode: structures exist at runtime.
    pub struct_name: Option<Box<str>>,
}

impl TypeValue {
    #[inline]
    pub fn new(kind: TypeBytecode, is_nullable: bool) -> Self {
        Self {
            kind,
            is_nullable,
            contained: Vec::new(),
            enum_name: None,
            struct_name: None,
        }
    }

    /// `struct<name>`: an instance of the structure `name`.
    #[inline]
    pub fn structure(name: impl Into<Box<str>>, is_nullable: bool) -> Self {
        Self {
            kind: TypeBytecode::Struct,
            is_nullable,
            contained: Vec::new(),
            enum_name: None,
            struct_name: Some(name.into()),
        }
    }

    /// `enum<name>`: a `uint` that only collects values of the enumeration `name`.
    #[inline]
    pub fn enumeration(name: impl Into<Box<str>>, is_nullable: bool) -> Self {
        Self {
            kind: TypeBytecode::UnsignedInt,
            is_nullable,
            contained: Vec::new(),
            enum_name: Some(name.into()),
            struct_name: None,
        }
    }

    #[inline]
    pub fn with_contained(kind: TypeBytecode, is_nullable: bool, contained: Vec<TypeValue>) -> Self {
        Self {
            kind,
            is_nullable,
            contained,
            enum_name: None,
            struct_name: None,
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
        // An enumeration only collects its own values; its values are plain numbers for
        // any other numeric type.
        if self.enum_name.is_some() && self.enum_name != other.enum_name {
            return false;
        }
        // A structure only collects instances of the same structure.
        if self.kind == TypeBytecode::Struct && self.struct_name != other.struct_name {
            return false;
        }

        if self.kind == TypeBytecode::Function {
            return self.can_collect_function(other);
        }

        self.contained
            .iter()
            .zip(other.contained.iter())
            .all(|(expected, actual)| expected.can_collect(actual))
    }
}

impl TypeValue {
    /// `function<R, P…>` collects `function<R2, P2…>` when `R` collects `R2` and every
    /// `P2` collects the matching `P`: a caller only passes `P` values and only expects an
    /// `R`. A `function<null, …>` ignores what the function returns, so it collects any
    /// return type. Both types have the same number of contained types.
    fn can_collect_function(&self, other: &TypeValue) -> bool {
        let (Some(expected_ret), Some(actual_ret)) = (self.contained.first(), other.contained.first())
        else {
            return false;
        };
        let return_ok = expected_ret.kind == TypeBytecode::Null || expected_ret.can_collect(actual_ret);
        return_ok
            && self.contained[1..]
                .iter()
                .zip(other.contained[1..].iter())
                .all(|(expected, actual)| actual.can_collect(expected))
    }
}

impl fmt::Display for TypeValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(name) = &self.enum_name {
            write!(f, "enum<{name}>")?;
            if !self.is_nullable {
                write!(f, "!")?;
            }
            return Ok(());
        }
        write!(f, "{}", self.kind.repr())?;
        if let Some(name) = &self.struct_name {
            write!(f, "<{name}>")?;
        }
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