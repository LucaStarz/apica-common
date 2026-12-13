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
}

pub const APICA_BYTECODE_COUNT: usize = (ApicaBytecode::ElementRef as usize) + 1;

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