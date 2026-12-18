#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaBytecode {
    Halt = 0x00,
    NoOperation = 0x01,
    Specification = 0x02,
    Entrypoint = 0x03,

    LoadConst = 0x04,
    LoadNull = 0x05,
    LoadTrue = 0x06,
    LoadFalse = 0x07,
    BuildList = 0x08,
    BuildType = 0x09,
    Pop = 0x0A,
    Dup = 0x0B,

    EnterScope = 0x0C,
    ExitScope = 0x0D,
    DeclareVar = 0x0E,
    DeclareConst = 0x0F,
    LoadVar = 0x10,
    StoreVar = 0x11,
    LoadGlobal = 0x12,
    StoreGlobal = 0x13,

    Call = 0x14,
    BuiltinFunctionCall = 0x15,
    BuiltinMethodCall = 0x16,

    Assign = 0x17,
    Negate = 0x18,
    Add = 0x19,
    AddAssignment = 0x1A,
    LeftIncrement = 0x1B,
    RightIncrement = 0x1C,
    Subtract = 0x1D,
    SubtractAssignment = 0x1E,
    LeftDecrement = 0x1F,
    RightDecrement = 0x20,
    Multiply = 0x21,
    MultiplyAssignment = 0x22,
    Divide = 0x23,
    DivideAssignment = 0x24,
    Modulo = 0x25,
    ModuloAssignment = 0x26,
    LeftShift = 0x27,
    LeftShiftAssignment = 0x28,
    RightShift = 0x29,
    RightShiftAssignment = 0x2A,
    BitwiseAnd = 0x2B,
    BitwiseAndAssignment = 0x2C,
    BitwiseOr = 0x2D,
    BitwiseOrAssignment = 0x2E,
    BitwiseXor = 0x2F,
    BitwiseXorAssignment = 0x30,
    BitwiseNot = 0x31,

    Equals = 0x32,
    NotEquals = 0x33,
    LessThan = 0x34,
    LessOrEquals = 0x35,
    GreaterThan = 0x36,
    GreaterOrEquals = 0x37,
    LogicalNot = 0x38,
    // 0x39 and 0x3A are reserved: `&&` and `||` compile to conditional jumps.

    MemberAccess = 0x3B,
    ConditionalMemberAccess = 0x3C,
    IndexAccess = 0x3D,
    IndexAssign = 0x4B,
    ReferenceOf = 0x3E,
    Dereference = 0x3F,
    Cast = 0x40,
    Typeof = 0x41,

    Jump = 0x42,
    JumpIfFalse = 0x43,
    JumpIfTrue = 0x44,
    LoopBack = 0x45,
    BlankReturn = 0x46,
    FilledReturn = 0x47,

    TryBegin = 0x48,
    TryEnd = 0x49,
    Throw = 0x4A,
    
    BuildDict = 0x4C,
    /// Pops `details` (nullable `string`) then `name` (`string!`) and pushes a new `error!`.
    BuildError = 0x4D,

    /// `LoadFunction <u16 function index> <BuildType function<…>>`: pushes the function
    /// declared at that index as a value of the given type.
    LoadFunction = 0x4E,
    /// `Lambda <BuildType function<…>> <u32 body length> <body>`: pushes a function value
    /// of the given type whose code starts at the body, then jumps over the body.
    Lambda = 0x4F,
    /// `CallValue <u8 argument count> <bool wants value>`: calls the function value
    /// found below the arguments. When `wants value` is true the call always leaves
    /// one value (`null` after a blank return); otherwise it leaves none.
    CallValue = 0x50,

    /// `BuildStruct <str name> <u16 field count> <str field name>…`: pops one value per
    /// field (the first field deepest) and pushes an instance of the structure `name`.
    BuildStruct = 0x51,
    /// `FieldGet <u16 field>`: pops an instance, or a reference to one, and pushes the
    /// value of its field.
    FieldGet = 0x52,
    /// `FieldRef <u16 field>`: pops a reference to an instance and pushes a reference to
    /// its field.
    FieldRef = 0x53,
    /// `FieldSet <u16 field>`: pops a reference to an instance, then a value; stores the
    /// value in the field and pushes it.
    FieldSet = 0x54,
    /// `BuiltinMethodCallOnPlace <u32 method> <u8 argument count>`: pops the arguments
    /// (the first deepest) then a reference to the receiver, calls the method, which
    /// modifies the receiver in place, and pushes its result (`null` when it has none).
    BuiltinMethodCallOnPlace = 0x55,
    /// `BuiltinMethodCallWithArguments <u32 method> <u8 argument count>`: pops the
    /// arguments (the first deepest) then the receiver, and pushes the result of the
    /// method, which does not modify its receiver. `BuiltinMethodCall` is the same
    /// without arguments.
    BuiltinMethodCallWithArguments = 0x56,

    /// `BuildIterator <u8 values per step>`: pops a list, a dict or a string and pushes
    /// the hidden list a `foreach` consumes, its next item last. One value per step is
    /// the element, the key or the character; two are its index (the key of a dict) then
    /// the element, the value or the character. A dict is visited in the order of its keys.
    /// From a reference to a list or a dict, the elements or values are references to
    /// those of the collection; the keys of a dict alone and the characters of a string
    /// cannot be referenced.
    BuildIterator = 0x57,
    /// `NextElement <u16 slot> <bool is global> <u8 values per step> <u32 distance>`:
    /// moves the values of the next step out of the iterator stored in a variable and
    /// pushes them, the last one on top. Jumps forward when nothing is left.
    NextElement = 0x58,

    /// `JumpIfNotNull <u32 distance>`: jumps forward when the value on top of the stack is
    /// not null, leaving it there; pops it otherwise. The opcode of `??`.
    JumpIfNotNull = 0x59,
    /// `ElementRef`: pops an index (or a key), then a reference to a list or a dict, and
    /// pushes a reference to the element (or the value), which must exist.
    ElementRef = 0x5A,

    /// `TextTable <u16 count> <str>…`: the texts of the program, each one written once. It
    /// is the first instruction of a bytecode that has texts.
    TextTable = 0x5B,
    /// `LoadText <u16 text>`: pushes a text of the table, without copying it.
    LoadText = 0x5C,
    /// `BuildNamedStruct <u16 name> <u16 field count> <u16 field name>…`: `BuildStruct`
    /// whose names are texts of the table.
    BuildNamedStruct = 0x5D,

    // Instructions that do the work of several others. Their operands are either on the
    // stack or written in the instruction (see `OperandKind`).
    /// `Operation <u8 operator> <u8 operands> <left> <right>`: pushes the result of a
    /// binary operator (`Add`, `LessThan`, `IndexAccess`…), named by its opcode or, since
    /// 0.14.0, by its typed form (`numbers::TypedOperator`). The low
    /// half of `operands` is the kind of the left one, the high half the kind of the right
    /// one. The variables are read in place: the collection of an `IndexAccess` is not copied.
    Operation = 0x5E,
    /// `JumpOnOperation <u8 operator> <bool expected> <u8 operands> <left> <right>
    /// <u32 distance>`: jumps forward when the result of the operator is `expected`.
    JumpOnOperation = 0x5F,
    /// `UpdateVariable <u8 operator> <bool is global> <u16 slot> <u8 operand> <right>`:
    /// `variable = variable operator right`, leaving nothing on the stack.
    UpdateVariable = 0x60,
    /// `ElementGet`: pops an index (or a key), then a reference to a collection, and pushes
    /// the element. `IndexAccess` without copying the collection.
    ElementGet = 0x61,
    /// `BuiltinMethodCallThrough <u32 method> <u8 argument count>`: pops the arguments (the
    /// first deepest) then a reference to the receiver, which the method does not modify,
    /// and pushes its result. `BuiltinMethodCallWithArguments` without copying the receiver.
    BuiltinMethodCallThrough = 0x62,
    /// `Unpack <u8 count>`: pops `count` types (the last one first), then a list of exactly
    /// `count` elements, and pushes its elements, each converted to its type: the arguments
    /// `f(...values)` gives. Since 0.14.0.
    Unpack = 0x63,
    /// `BuiltinFunctionCallSpread <u32 function> <u8 argument count>`: `BuiltinFunctionCall`
    /// whose last argument is a list that stands for its elements: `APICA::LogInfo(a, ...values)`.
    /// Since 0.14.0.
    BuiltinFunctionCallSpread = 0x64,
    /// `SwitchTable <u16 table> <u8 key kind> <u16 count> (<key> <u32 distance>)…
    /// <u32 default distance>`: pops a value and jumps forward to the distance of the equal
    /// key, else to the default one; the distances start at the end of the instruction. The
    /// keys are of one kind (`SwitchKey`) and differ; a value of another kind, or null, takes
    /// the default. `table` numbers the instruction in the program, from 0. Since 0.14.0.
    SwitchTable = 0x65,

    // Instructions on a place: a variable, then the attributes and the elements followed from
    // it (`enemies[i].position.x`). It is written in the instruction (see `PlaceStep`), so
    // nothing is copied and no reference is made.
    /// `LoadPlace <place>`: pushes the value of a place. Since 0.14.0.
    LoadPlace = 0x66,
    /// `StorePlace <place> <u8 operand> <value>`: `place = value`, leaving nothing on the
    /// stack. The last step is an attribute or an element. Since 0.14.0.
    StorePlace = 0x67,
    /// `UpdatePlace <u8 operator> <place> <u8 operand> <right>`: `place = place operator
    /// right`, leaving nothing on the stack. Since 0.14.0.
    UpdatePlace = 0x68,

    /// `Compute <u8 operator> <u16 slot> <u8 operands> <left> <right>`: `local = left operator
    /// right` on numbers whose result is of the type of the variable, which is not constant.
    /// Leaves nothing on the stack. Since 0.14.0.
    Compute = 0x69,
    /// `StepLoop <u8 operator> <u16 slot> <u8 comparison> <u8 operands> <step> <limit>
    /// <u32 distance>`: `local = local operator step`, then jumps back when `local comparison
    /// limit` is true: the end of a `for`. Since 0.14.0.
    StepLoop = 0x6A,
    /// `LoadSmall <u8 type> <i16>`: `LoadConst` for a whole number that 16 bits hold, an `int`, an
    /// `uint`, a `float` or a `char`. Since 0.14.0.
    LoadSmall = 0x6B,
}

/// Steps of a place.
///
/// A place is `<u8 length> <u8 head> <u16 slot> <step>…`: `length` counts the bytes after it.
/// The bit 7 of `head` tells whether the variable is global, the bits 4 to 6 count the indexes
/// taken from the stack (the first one deepest, all of them below the other operands of the
/// instruction) and the bits 0 to 3 count the steps. A step is `<u8 tag>`, then its operand. A
/// step from a reference starts from what it designates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlaceStep {
    /// An element. The tag is the `OperandKind` of its index (or its key), whose bytes follow;
    /// a place cannot be the index of another one.
    Element(OperandKind),
    /// `<u16 field>`: an attribute of an instance. The tag is `0x10`.
    Field,
    /// What a reference designates. The tag is `0x11`.
    Dereference,
}

impl PlaceStep {
    /// The most steps in a place.
    pub const MAX_STEPS: usize = 15;
    /// The most indexes a place takes from the stack.
    pub const MAX_STACKED: usize = 7;

    #[inline(always)]
    pub const fn tag(self) -> u8 {
        match self {
            Self::Element(kind) => kind as u8,
            Self::Field => 0x10,
            Self::Dereference => 0x11,
        }
    }

    #[inline(always)]
    pub const fn from_tag(tag: u8) -> Option<Self> {
        match tag {
            0x10 => Some(Self::Field),
            0x11 => Some(Self::Dereference),
            _ => match OperandKind::from_u8(tag) {
                Some(OperandKind::Place) | None => None,
                Some(kind) => Some(Self::Element(kind)),
            },
        }
    }
}

/// The keys of a `SwitchTable`.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SwitchKey {
    /// `<i64>`.
    Int = 0,
    /// `<u64>`.
    UnsignedInt = 1,
    /// `<u32>`: a code point.
    Char = 2,
    /// `<u16>`: a text of the table.
    Text = 3,
}

impl SwitchKey {
    #[inline(always)]
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Int),
            1 => Some(Self::UnsignedInt),
            2 => Some(Self::Char),
            3 => Some(Self::Text),
            _ => None,
        }
    }

    /// Bytes of a key.
    #[inline(always)]
    pub const fn size(self) -> usize {
        match self {
            Self::Int | Self::UnsignedInt => 8,
            Self::Char => 4,
            Self::Text => 2,
        }
    }
}

/// Where an operand of `Operation`, `JumpOnOperation` or `UpdateVariable` comes from.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OperandKind {
    /// Popped from the stack (the right operand first).
    Stack = 0,
    /// `<u16 slot>`: a local variable.
    Local = 1,
    /// `<u16 slot>`: a global variable.
    Global = 2,
    /// `<u16>`: a `uint`.
    SmallUint = 3,
    /// `<u64>`: a `uint`.
    Uint = 4,
    /// `<u64>`: an `int`.
    Int = 5,
    /// `<u64>`: the bits of a `float`.
    Float = 6,
    /// `<u16>`: a text of the table.
    Text = 7,
    /// A place (see `PlaceStep`) that takes nothing from the stack. Since 0.14.0.
    Place = 8,
    /// `<i16>`: an `int`. Since 0.14.0.
    SmallInt = 9,
}

impl OperandKind {
    #[inline(always)]
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Stack),
            1 => Some(Self::Local),
            2 => Some(Self::Global),
            3 => Some(Self::SmallUint),
            4 => Some(Self::Uint),
            5 => Some(Self::Int),
            6 => Some(Self::Float),
            7 => Some(Self::Text),
            8 => Some(Self::Place),
            9 => Some(Self::SmallInt),
            _ => None,
        }
    }

    /// Bytes that follow in the instruction. A place adds to this one those that it counts.
    #[inline(always)]
    pub const fn size(self) -> usize {
        match self {
            Self::Stack => 0,
            Self::Place => 1,
            Self::Local | Self::Global | Self::SmallUint | Self::SmallInt | Self::Text => 2,
            Self::Uint | Self::Int | Self::Float => 8,
        }
    }
}

pub const APICA_BYTECODE_COUNT: usize = (ApicaBytecode::LoadSmall as usize) + 1;

/// Values below `APICA_BYTECODE_COUNT` that name no opcode (former `LogicalAnd` and
/// `LogicalOr`).
pub const RESERVED_APICA_BYTECODES: &[u8] = &[0x39, 0x3A];

impl ApicaBytecode {
    #[inline(always)]
    pub const fn from_u8(raw: u8) -> Option<Self> {
        if (raw as usize) < APICA_BYTECODE_COUNT && raw != 0x39 && raw != 0x3A {
            // SAFETY: every value below the count, except the reserved ones, is a variant.
            Some(unsafe { core::mem::transmute::<u8, Self>(raw) })
        } else {
            None
        }
    }
}