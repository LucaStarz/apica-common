#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeBytecode {
    Null = 0x00,
    Any = 0x01,
    Int = 0x02,
    UnsignedInt = 0x03,
    Float = 0x04,
    Bool = 0x05,
    Char = 0x06,
    String = 0x07,
    Error = 0x08,
    Type = 0x09,
    Reference = 0x0A,
    List = 0x0B,
    Dict = 0x0C,
    /// `function<return, param…>`: the first contained type is the return type
    /// (`null` for a function that returns nothing), the others are the parameters.
    Function = 0x0D,
    /// `struct<Name>`: an instance of the user structure `Name`. In bytecode the name
    /// follows the type, as a string.
    Struct = 0x0E,
    /// `set<element>`: values without order nor repetition. Since 0.14.0.
    Set = 0x0F,
}

pub const TYPE_BYTECODE_COUNT: usize = (TypeBytecode::Set as usize) + 1;

impl TypeBytecode {
    pub const ALL: [Self; TYPE_BYTECODE_COUNT] = [
        Self::Null, Self::Any, Self::Int, Self::UnsignedInt, Self::Float, Self::Bool,
        Self::Char, Self::String, Self::Error, Self::Type, Self::Reference, Self::List,
        Self::Dict, Self::Function, Self::Struct, Self::Set,
    ];

    pub const SOURCE_NAMEABLE: &'static [Self] = &[
        Self::Any, Self::Int, Self::UnsignedInt, Self::Float, Self::Bool, Self::Char,
        Self::String, Self::Error, Self::Type, Self::Reference, Self::List, Self::Dict,
        Self::Function, Self::Set,
    ];

    #[inline]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::SOURCE_NAMEABLE.iter().copied().find(|t| t.repr() == name)
    }

    #[inline(always)]
    pub const fn from_u8(raw: u8) -> Option<Self> {
        if (raw as usize) < TYPE_BYTECODE_COUNT {
            Some(unsafe { core::mem::transmute::<u8, Self>(raw) })
        } else {
            None
        }
    }

    #[inline]
    pub const fn repr(self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Any => "any",
            Self::Int => "int",
            Self::UnsignedInt => "uint",
            Self::Float => "float",
            Self::Bool => "bool",
            Self::Char => "char",
            Self::String => "string",
            Self::Error => "error",
            Self::Type => "type",
            Self::Reference => "reference",
            Self::List => "list",
            Self::Dict => "dict",
            Self::Function => "function",
            Self::Struct => "struct",
            Self::Set => "set",
        }
    }
}