#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinMethodBytecode {
    Length = 0x00,
    IsEmpty = 0x01,

    BinaryRepresentation = 0x02,
    OctalRepresentation = 0x03,
    HexadecimalRepresentation = 0x04,

    Name = 0x05,
    Details = 0x06,
    StackTrace = 0x07,

    // Methods that modify their receiver, called with `BuiltinMethodCallOnPlace`.
    Push = 0x08,
    Pop = 0x09,
    Insert = 0x0A,
    RemoveAt = 0x0B,
    Remove = 0x0C,
    Clear = 0x0D,

    // Strings, lists and dictionaries; those taking arguments are called with
    // `BuiltinMethodCallWithArguments`.
    Contains = 0x0E,
    StartsWith = 0x0F,
    EndsWith = 0x10,
    ToUpper = 0x11,
    ToLower = 0x12,
    Trim = 0x13,
    Split = 0x14,
    Replace = 0x15,
    Substring = 0x16,
    IndexOf = 0x17,
    RandomChoice = 0x18,
    Keys = 0x19,
    Values = 0x1A,
    HasKey = 0x1B,

    // Lists, modified in place.
    Reverse = 0x1C,
    Sort = 0x1D,
    Shuffle = 0x1E,
}

pub const BUILTIN_METHOD_BYTECODE_COUNT: usize = (BuiltinMethodBytecode::Shuffle as usize) + 1;

impl BuiltinMethodBytecode {
    /// Whether the method modifies its receiver: it is called on a place (a variable,
    /// an attribute, a reference) with `BuiltinMethodCallOnPlace`.
    #[inline]
    pub const fn modifies_receiver(self) -> bool {
        matches!(
            self,
            Self::Push
                | Self::Pop
                | Self::Insert
                | Self::RemoveAt
                | Self::Remove
                | Self::Clear
                | Self::Reverse
                | Self::Sort
                | Self::Shuffle
        )
    }

    /// Whether the method can also be read as a property, without parentheses
    /// (`text.length`), through `MemberAccess`.
    #[inline]
    pub const fn is_property(self) -> bool {
        matches!(self, Self::Length | Self::IsEmpty | Self::Name | Self::Details | Self::StackTrace)
    }

    /// Name of the method in source code.
    pub const fn source_name(self) -> &'static str {
        match self {
            Self::Length => "length",
            Self::IsEmpty => "is_empty",
            Self::BinaryRepresentation => "bin_repr",
            Self::OctalRepresentation => "oct_repr",
            Self::HexadecimalRepresentation => "hex_repr",
            Self::Name => "name",
            Self::Details => "details",
            Self::StackTrace => "stack_trace",
            Self::Push => "push",
            Self::Pop => "pop",
            Self::Insert => "insert",
            Self::RemoveAt => "remove_at",
            Self::Remove => "remove",
            Self::Clear => "clear",
            Self::Contains => "contains",
            Self::StartsWith => "starts_with",
            Self::EndsWith => "ends_with",
            Self::ToUpper => "to_upper",
            Self::ToLower => "to_lower",
            Self::Trim => "trim",
            Self::Split => "split",
            Self::Replace => "replace",
            Self::Substring => "substring",
            Self::IndexOf => "index_of",
            Self::RandomChoice => "random_choice",
            Self::Keys => "keys",
            Self::Values => "values",
            Self::HasKey => "has_key",
            Self::Reverse => "reverse",
            Self::Sort => "sort",
            Self::Shuffle => "shuffle",
        }
    }

    #[inline(always)]
    pub const fn from_u32(raw: u32) -> Option<Self> {
        if (raw as usize) < BUILTIN_METHOD_BYTECODE_COUNT {
            Some(unsafe { core::mem::transmute::<u32, Self>(raw) })
        } else {
            None
        }
    }
}