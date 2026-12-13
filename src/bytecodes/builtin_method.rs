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

    // Any value to text and back.
    Serialize = 0x1F,
    Deserialize = 0x20,

    // Strings (`join` on lists of any element).
    Join = 0x21,
    Repeat = 0x22,
    PadLeft = 0x23,
    PadRight = 0x24,
    CharAt = 0x25,
    Chars = 0x26,
    Count = 0x27,
    LastIndexOf = 0x28,
    // Characters, and strings whose every character matches.
    IsDigit = 0x29,
    IsAlpha = 0x2A,
    IsWhitespace = 0x2B,
    TrimStart = 0x2C,
    TrimEnd = 0x2D,

    // Lists and dictionaries, read.
    Slice = 0x2E,
    First = 0x2F,
    Last = 0x30,
    Sum = 0x31,
    Min = 0x32,
    Max = 0x33,
    Get = 0x34,

    // Lists and dictionaries, modified in place.
    Extend = 0x35,
    Fill = 0x36,
    Merge = 0x37,

    // Strings to numbers, `null` when they are not one.
    ToInt = 0x38,
    ToUint = 0x39,
    ToFloat = 0x3A,

    // Lists, calling a function on each element.
    Map = 0x3B,
    Filter = 0x3C,
    Find = 0x3D,
    Any = 0x3E,
    All = 0x3F,
    SortBy = 0x40,
}

pub const BUILTIN_METHOD_BYTECODE_COUNT: usize = (BuiltinMethodBytecode::SortBy as usize) + 1;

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
                | Self::Extend
                | Self::Fill
                | Self::Merge
                | Self::SortBy
        )
    }

    /// Whether the method takes a function it calls on each element of a list. The
    /// virtual machine runs these calls itself, as ordinary calls.
    #[inline]
    pub const fn takes_function(self) -> bool {
        matches!(self, Self::Map | Self::Filter | Self::Find | Self::Any | Self::All | Self::SortBy)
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
            Self::Serialize => "serialize",
            Self::Deserialize => "deserialize",
            Self::Join => "join",
            Self::Repeat => "repeat",
            Self::PadLeft => "pad_left",
            Self::PadRight => "pad_right",
            Self::CharAt => "char_at",
            Self::Chars => "chars",
            Self::Count => "count",
            Self::LastIndexOf => "last_index_of",
            Self::IsDigit => "is_digit",
            Self::IsAlpha => "is_alpha",
            Self::IsWhitespace => "is_whitespace",
            Self::TrimStart => "trim_start",
            Self::TrimEnd => "trim_end",
            Self::Slice => "slice",
            Self::First => "first",
            Self::Last => "last",
            Self::Sum => "sum",
            Self::Min => "min",
            Self::Max => "max",
            Self::Get => "get",
            Self::Extend => "extend",
            Self::Fill => "fill",
            Self::Merge => "merge",
            Self::ToInt => "to_int",
            Self::ToUint => "to_uint",
            Self::ToFloat => "to_float",
            Self::Map => "map",
            Self::Filter => "filter",
            Self::Find => "find",
            Self::Any => "any",
            Self::All => "all",
            Self::SortBy => "sort_by",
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