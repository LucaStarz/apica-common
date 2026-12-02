#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinFunctionBytecode {
    QuitApplication = 0x00,
    LoadApplication = 0x01,
    LoadNewApicaDistribuable = 0x2A,
    GetInstalledApps = 0x2B,
    GetAppVersion = 0x2C,
    LoadAppIcon = 0x35,

    LogInfo = 0x02,
    LogInfoNewLine = 0x03,
    LogSuccess = 0x04,
    LogSuccessNewLine = 0x05,
    LogWarning = 0x06,
    LogWarningNewLine = 0x07,
    LogError = 0x08,
    LogErrorNewLine = 0x09,

    SetWindowTitle = 0x0A,
    SetWindowResizable = 0x0B,
    SetWindowClearColor = 0x0C,
    SetWindowSize = 0x0D,

    IsKeyJustReleased = 0x0E,
    IsKeyReleased = 0x0F,
    IsKeyJustPressed = 0x10,
    IsKeyPressed = 0x11,

    LoadSpritesheet2D = 0x12,
    UnloadSpritesheet2D = 0x13,
    DrawSprite2DAt = 0x14,
    DrawSprite2DScaledAt = 0x34,
    GetSpritesheet2DColumns = 0x15,
    GetSpritesheet2DRows = 0x16,
    GetSpritesheet2DFrames = 0x17,

    SetSystemLanguage = 0x18,
    SetSystemBirthday = 0x24,
    SetSystemHourFormat = 0x26,
    SetSystemFavoriteColor = 0x28,
    GetSystemLanguage = 0x19,
    GetSystemBirthday = 0x25,
    GetSystemHourFormat = 0x27,
    GetSystemFavoriteColor = 0x29,

    GetDeltaTime = 0x1A,
    GetFormattedDateTime = 0x1B,
    GetActualFormattedDateTime = 0x1C,
    GetActualMilliTimestamp = 0x1D,

    LoadFont = 0x1E,
    UnloadFont = 0x1F,
    DisplayTextAt = 0x20,

    LoadShader = 0x21,
    UnloadShader = 0x22,
    UseShader = 0x23,

    DrawRectangleAt = 0x2D,
    DrawRectangleOutlineAt = 0x2E,
    DrawCircleAt = 0x2F,
    DrawCircleOutlineAt = 0x30,
    DrawEllipseAt = 0x31,
    DrawEllipseOutlineAt = 0x32,
    DrawLineAt = 0x33,
}

pub const BUILTIN_FUNCTION_BYTECODE_COUNT: usize =
    (BuiltinFunctionBytecode::LoadAppIcon as usize) + 1;

impl BuiltinFunctionBytecode {
    #[inline(always)]
    pub const fn from_u32(raw: u32) -> Option<Self> {
        if (raw as usize) < BUILTIN_FUNCTION_BYTECODE_COUNT {
            Some(unsafe { core::mem::transmute::<u32, Self>(raw) })
        } else {
            None
        }
    }
}
