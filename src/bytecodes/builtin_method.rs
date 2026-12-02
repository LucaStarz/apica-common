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
}

pub const BUILTIN_METHOD_BYTECODE_COUNT: usize = (BuiltinMethodBytecode::Clear as usize) + 1;

impl BuiltinMethodBytecode {
    /// Whether the method modifies its receiver: it is called on a place (a variable,
    /// an attribute, a reference) with `BuiltinMethodCallOnPlace`.
    #[inline]
    pub const fn modifies_receiver(self) -> bool {
        matches!(self, Self::Push | Self::Pop | Self::Insert | Self::RemoveAt | Self::Remove | Self::Clear)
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