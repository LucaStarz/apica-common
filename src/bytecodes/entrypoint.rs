#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntrypointBytecode {
    Init = 0x00,
    Update = 0x01,
    Quit = 0x02,
}

pub const ENTRYPOINT_BYTECODE_COUNT: usize = (EntrypointBytecode::Quit as usize) + 1;

impl EntrypointBytecode {
    pub const ALL: [Self; ENTRYPOINT_BYTECODE_COUNT] = [Self::Init , Self::Update, Self::Quit];

    #[inline]
    pub fn name(self) -> &'static str {
        match self {
            Self::Init => "init",
            Self::Update => "update",
            Self::Quit => "quit",
        }
    }

    #[inline]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|e| e.name() == name)
    }

    #[inline(always)]
    pub const fn from_u8(raw: u8) -> Option<Self> {
        if (raw as usize) < ENTRYPOINT_BYTECODE_COUNT {
            Some(unsafe { core::mem::transmute::<u8, Self>(raw) })
        } else {
            None
        }
    }
}