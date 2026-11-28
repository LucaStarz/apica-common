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
}

pub const BUILTIN_METHOD_BYTECODE_COUNT: usize = (BuiltinMethodBytecode::StackTrace as usize) + 1;

impl BuiltinMethodBytecode {
    #[inline(always)]
    pub const fn from_u32(raw: u32) -> Option<Self> {
        if (raw as usize) < BUILTIN_METHOD_BYTECODE_COUNT {
            Some(unsafe { core::mem::transmute::<u32, Self>(raw) })
        } else {
            None
        }
    }
}