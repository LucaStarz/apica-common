#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpecificationBytecode {
    // 0x0000 and 0x0001 are reserved (former `EndOfSpecification` and `IdCount`).
    Title = 0x0002,
    Id = 0x0003,
    Version = 0x0004,

    WindowWidth = 0x0005,
    WindowHeight = 0x0006,
    RendererWidth = 0x0007,
    RendererHeight = 0x0008,

    LoggerActivation = 0x0009,

    /// Path of the application's icon image, relative to its directory.
    Icon = 0x000A,
}

pub const SPECIFICATION_BYTECODE_COUNT: usize =
    (SpecificationBytecode::Icon as usize) + 1;

impl SpecificationBytecode {
    pub const SOURCE_FIELDS: &'static [Self] = &[
        Self::Title, Self::Id, Self::Version, Self::LoggerActivation,
        Self::WindowWidth, Self::WindowHeight, Self::RendererWidth, Self::RendererHeight,
        Self::Icon,
    ];

    #[inline]
    pub const fn source_name(self) -> Option<&'static str> {
        match self {
            Self::Title => Some("title"),
            Self::Id => Some("id"),
            Self::Version => Some("version"),
            Self::LoggerActivation => Some("logger"),
            Self::WindowWidth => Some("width"),
            Self::WindowHeight => Some("height"),
            Self::RendererWidth => Some("renderer_width"),
            Self::RendererHeight => Some("renderer_height"),
            Self::Icon => Some("icon"),
        }
    }

    #[inline]
    pub fn from_source_name(name: &str) -> Option<Self> {
        Self::SOURCE_FIELDS.iter().copied().find(|s| s.source_name() == Some(name))
    }

    #[inline(always)]
    pub const fn from_u16(raw: u16) -> Option<Self> {
        if (raw as usize) < SPECIFICATION_BYTECODE_COUNT && raw >= Self::Title as u16 {
            // SAFETY: every value from `Title` up to the count is a variant.
            Some(unsafe { core::mem::transmute::<u16, Self>(raw) })
        } else {
            None
        }
    }
}