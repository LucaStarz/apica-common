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
    Reduce = 0x41,
    Zip = 0x42,
    GroupBy = 0x43,

    Distinct = 0x44,

    // Lists, calling a function on each element (`count` and `sort` given a function).
    FindIndex = 0x45,
    FindLast = 0x46,
    CountWhere = 0x47,
    RemoveWhere = 0x48,
    // Lists, modified in place.
    RemoveValue = 0x49,
    Swap = 0x4A,
    // Lists, read.
    GetOr = 0x4B,
    // Lists, modified in place.
    RemoveRange = 0x4C,
    InsertAll = 0x4D,
    // Copies of lists (`reversed` also on strings).
    Reversed = 0x4E,
    Sorted = 0x4F,
    Shuffled = 0x50,
    // Lists, sorted in place with a comparison function.
    SortWith = 0x51,
    // Lists, read.
    Union = 0x52,
    Intersect = 0x53,
    Except = 0x54,
    // Lists, modified in place.
    Resize = 0x55,
    // Strings (`isAlphanumeric`, `isUpper`, `isLower` and `codePoint` also on characters).
    Capitalize = 0x56,
    ToTitleCase = 0x57,
    Lines = 0x58,
    Words = 0x59,
    RemovePrefix = 0x5A,
    RemoveSuffix = 0x5B,
    ReplaceFirst = 0x5C,
    IsAlphanumeric = 0x5D,
    IsUpper = 0x5E,
    IsLower = 0x5F,
    EqualsIgnoreCase = 0x60,
    Compare = 0x61,
    CodePoint = 0x62,
    Truncate = 0x63,
    Center = 0x64,
    Matches = 0x65,
    FindAll = 0x66,
    // Members of an enumeration: the argument is the list of its members.
    Next = 0x67,
    Previous = 0x68,
    /// `set.add(value)`, since 0.14.0.
    Add = 0x69,
    /// `set.isSubsetOf(other)`, since 0.14.0.
    IsSubsetOf = 0x6A,
}

pub const BUILTIN_METHOD_BYTECODE_COUNT: usize = (BuiltinMethodBytecode::IsSubsetOf as usize) + 1;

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
                | Self::RemoveWhere
                | Self::RemoveValue
                | Self::Swap
                | Self::RemoveRange
                | Self::InsertAll
                | Self::SortWith
                | Self::Resize
                | Self::Add
        )
    }

    /// Whether the method takes a function it calls on each element of a list. The
    /// virtual machine runs these calls itself, as ordinary calls.
    #[inline]
    pub const fn takes_function(self) -> bool {
        matches!(
            self,
            Self::Map
                | Self::Filter
                | Self::Find
                | Self::Any
                | Self::All
                | Self::SortBy
                | Self::Reduce
                | Self::Zip
                | Self::GroupBy
                | Self::FindIndex
                | Self::FindLast
                | Self::CountWhere
                | Self::RemoveWhere
                | Self::SortWith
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
            Self::IsEmpty => "isEmpty",
            Self::BinaryRepresentation => "binRepr",
            Self::OctalRepresentation => "octRepr",
            Self::HexadecimalRepresentation => "hexRepr",
            Self::Name => "name",
            Self::Details => "details",
            Self::StackTrace => "stackTrace",
            Self::Push => "push",
            Self::Pop => "pop",
            Self::Insert => "insert",
            Self::RemoveAt => "removeAt",
            Self::Remove => "remove",
            Self::Clear => "clear",
            Self::Contains => "contains",
            Self::StartsWith => "startsWith",
            Self::EndsWith => "endsWith",
            Self::ToUpper => "toUpper",
            Self::ToLower => "toLower",
            Self::Trim => "trim",
            Self::Split => "split",
            Self::Replace => "replace",
            Self::Substring => "substring",
            Self::IndexOf => "indexOf",
            Self::RandomChoice => "randomChoice",
            Self::Keys => "keys",
            Self::Values => "values",
            Self::HasKey => "hasKey",
            Self::Reverse => "reverse",
            Self::Sort => "sort",
            Self::Shuffle => "shuffle",
            Self::Serialize => "serialize",
            Self::Deserialize => "deserialize",
            Self::Join => "join",
            Self::Repeat => "repeat",
            Self::PadLeft => "padLeft",
            Self::PadRight => "padRight",
            Self::CharAt => "charAt",
            Self::Chars => "chars",
            Self::Count => "count",
            Self::LastIndexOf => "lastIndexOf",
            Self::IsDigit => "isDigit",
            Self::IsAlpha => "isAlpha",
            Self::IsWhitespace => "isWhitespace",
            Self::TrimStart => "trimStart",
            Self::TrimEnd => "trimEnd",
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
            Self::ToInt => "toInt",
            Self::ToUint => "toUint",
            Self::ToFloat => "toFloat",
            Self::Map => "map",
            Self::Filter => "filter",
            Self::Find => "find",
            Self::Any => "any",
            Self::All => "all",
            Self::SortBy => "sortBy",
            Self::Reduce => "reduce",
            Self::Zip => "zip",
            Self::GroupBy => "groupBy",
            Self::Distinct => "distinct",
            Self::FindIndex => "findIndex",
            Self::FindLast => "findLast",
            Self::CountWhere => "count",
            Self::RemoveWhere => "removeWhere",
            Self::RemoveValue => "removeValue",
            Self::Swap => "swap",
            Self::GetOr => "getOr",
            Self::RemoveRange => "removeRange",
            Self::InsertAll => "insertAll",
            Self::Reversed => "reversed",
            Self::Sorted => "sorted",
            Self::Shuffled => "shuffled",
            Self::SortWith => "sort",
            Self::Union => "union",
            Self::Intersect => "intersect",
            Self::Except => "except",
            Self::Resize => "resize",
            Self::Capitalize => "capitalize",
            Self::ToTitleCase => "toTitleCase",
            Self::Lines => "lines",
            Self::Words => "words",
            Self::RemovePrefix => "removePrefix",
            Self::RemoveSuffix => "removeSuffix",
            Self::ReplaceFirst => "replaceFirst",
            Self::IsAlphanumeric => "isAlphanumeric",
            Self::IsUpper => "isUpper",
            Self::IsLower => "isLower",
            Self::EqualsIgnoreCase => "equalsIgnoreCase",
            Self::Compare => "compare",
            Self::CodePoint => "codePoint",
            Self::Truncate => "truncate",
            Self::Center => "center",
            Self::Matches => "matches",
            Self::FindAll => "findAll",
            Self::Next => "next",
            Self::Previous => "previous",
            Self::Add => "add",
            Self::IsSubsetOf => "isSubsetOf",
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