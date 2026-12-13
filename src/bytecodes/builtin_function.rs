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

    RandomInt = 0x36,
    RandomUint = 0x37,
    RandomFloat = 0x38,
    RandomFloatRange = 0x39,
    RandomBool = 0x3A,
    Chance = 0x3B,
    SetRandomSeed = 0x3C,

    /// Numeric builtins: the result has the type of the arguments (`float` if one is a
    /// float, else `int` if one is an int, else `uint`).
    Abs = 0x3D,
    Sign = 0x3E,
    Min = 0x3F,
    Max = 0x40,
    Clamp = 0x41,
    Sqrt = 0x42,
    Pow = 0x43,
    Floor = 0x44,
    Ceil = 0x45,
    Round = 0x46,
    Lerp = 0x47,
    Sin = 0x48,
    Cos = 0x49,
    Tan = 0x4A,
    Atan2 = 0x4B,
    ToRadians = 0x4C,
    ToDegrees = 0x4D,
    Distance = 0x4E,
    Angle = 0x4F,

    ParseInt = 0x50,
    ParseUint = 0x51,
    ParseFloat = 0x52,

    GetMouseX = 0x53,
    GetMouseY = 0x54,
    IsMouseButtonJustReleased = 0x55,
    IsMouseButtonReleased = 0x56,
    IsMouseButtonJustPressed = 0x57,
    IsMouseButtonPressed = 0x58,
    GetMouseWheel = 0x59,

    GetWindowWidth = 0x5A,
    GetWindowHeight = 0x5B,
    GetRendererWidth = 0x5C,
    GetRendererHeight = 0x5D,
    GetFPS = 0x5E,
    GetElapsedTime = 0x5F,
    MeasureTextWidth = 0x60,
    MeasureTextHeight = 0x61,

    CheckRectsCollision = 0x62,
    CheckCirclesCollision = 0x63,
    CheckCircleRectCollision = 0x64,
    IsPointInRect = 0x65,
    IsPointInCircle = 0x66,

    DrawSprite2DExAt = 0x67,
    DrawTriangleAt = 0x68,
    DrawTriangleOutlineAt = 0x69,
    SetCamera = 0x6A,
    ResetCamera = 0x6B,
    GetMouseWorldX = 0x6C,
    GetMouseWorldY = 0x6D,
    /// Colours are `0xAARRGGBB`: `RGBColor` gives an opaque one (`0xFF` alpha).
    RGBColor = 0x6E,
    RGBAColor = 0x6F,

    /// Sounds are loaded from the application directory; one of them can be played as
    /// the music (a single channel per application).
    LoadSound = 0x70,
    UnloadSound = 0x71,
    PlaySound = 0x72,
    PlayMusic = 0x73,
    StopMusic = 0x74,
    PauseMusic = 0x75,
    ResumeMusic = 0x76,
    SetMusicVolume = 0x77,
    SetMasterVolume = 0x78,
    GetMasterVolume = 0x79,

    HSVColor = 0x7A,
    LerpColor = 0x7B,
    ColorWithAlpha = 0x7C,
    EaseIn = 0x7D,
    EaseOut = 0x7E,
    EaseInOut = 0x7F,
    Wrap = 0x80,
    MoveTowards = 0x81,
    Asin = 0x82,
    Acos = 0x83,
    Log = 0x84,
    Exp = 0x85,
    Noise2D = 0x86,

    ShakeCamera = 0x87,
    DisplayTextColoredAt = 0x88,
    DrawRoundedRectangleAt = 0x89,
    DrawRoundedRectangleOutlineAt = 0x8A,

    // Files of the application, in its own directory.
    OpenFile = 0x8B,
    CloseFile = 0x8C,
    ReadFile = 0x8D,
    ReadLine = 0x8E,
    WriteFile = 0x8F,
    WriteLine = 0x90,
    FileExists = 0x91,
    DeleteFile = 0x92,
    ListFiles = 0x93,
    CreateDirectory = 0x94,

    HexColor = 0x95,

    // Inputs and window.
    GetCharPressed = 0x96,
    IsGamepadConnected = 0x97,
    IsGamepadButtonPressed = 0x98,
    IsGamepadButtonJustPressed = 0x99,
    IsGamepadButtonJustReleased = 0x9A,
    IsGamepadButtonReleased = 0x9B,
    GetGamepadAxis = 0x9C,
    SetFullscreen = 0x9D,
    IsFullscreen = 0x9E,
    SetCursorVisible = 0x9F,
    GetClipboardText = 0xA0,
    SetClipboardText = 0xA1,

    // Audio.
    StopSound = 0xA2,
    SetSoundPitch = 0xA3,
    IsSoundPlaying = 0xA4,
    IsMusicPlaying = 0xA5,
    GetMusicPosition = 0xA6,
    SeekMusic = 0xA7,

    // Colours.
    GetColorRed = 0xA8,
    GetColorGreen = 0xA9,
    GetColorBlue = 0xAA,
    GetColorAlpha = 0xAB,
    LightenColor = 0xAC,
    DarkenColor = 0xAD,
    InvertColor = 0xAE,

    // Drawing.
    DrawPixelAt = 0xAF,
    DrawPolygonAt = 0xB0,
    DrawPolygonOutlineAt = 0xB1,
    DrawArcAt = 0xB2,
    DrawSectorAt = 0xB3,
    CreateCanvas = 0xB4,
    UnloadCanvas = 0xB5,
    BeginCanvas = 0xB6,
    EndCanvas = 0xB7,
    ClearCanvas = 0xB8,
    DrawCanvasAt = 0xB9,
    DrawCanvasExAt = 0xBA,

    // Maths, text and time.
    SmoothStep = 0xBB,
    Fract = 0xBC,
    Hypot = 0xBD,
    Remap = 0xBE,
    FormatFloat = 0xBF,
    GetActualTimestamp = 0xC0,

    // Text layout and clipping.
    DisplayTextAlignedAt = 0xC1,
    DisplayTextWrappedAt = 0xC2,
    MeasureWrappedTextHeight = 0xC3,
    BeginClip = 0xC4,
    EndClip = 0xC5,

    // Applications and window.
    UninstallApp = 0xC6,
    IsWindowFocused = 0xC7,
    GetAppName = 0xC8,
    GetOwnVersion = 0xC9,

    // Games.
    CheckLinesCollision = 0xCA,
    CheckLineRectCollision = 0xCB,
    IsPointInPolygon = 0xCC,
    GetMouseDeltaX = 0xCD,
    GetMouseDeltaY = 0xCE,
    VibrateGamepad = 0xCF,
    SetBlendMode = 0xD0,

    // Files of the application.
    RenameFile = 0xD1,
    CopyFile = 0xD2,
    DirectoryExists = 0xD3,
    GetFileSize = 0xD4,

    // Shader parameters and drawing.
    SetShaderFloat = 0xD5,
    SetShaderColor = 0xD6,
    DrawTilemapAt = 0xD7,
    DrawSprite2DRegionAt = 0xD8,
    DrawGradientRectangleAt = 0xD9,
    SaveScreenshot = 0xDA,

    // Keys and moves.
    GetLastKeyPressed = 0xDB,
    GetKeyName = 0xDC,
    MoveRect = 0xDD,

    // Audio.
    SetSoundPan = 0xDE,
    FadeMusic = 0xDF,
    GetMusicLength = 0xE0,

    // Maps, animations and camera.
    MoveRectInTilemap = 0xE1,
    GetAnimationFrame = 0xE2,
    WorldToScreenX = 0xE3,
    WorldToScreenY = 0xE4,
    SetCameraBounds = 0xE5,
    SetCameraRotation = 0xE6,

    // Timers and animations, run by the virtual machine before `update`.
    After = 0xE7,
    Every = 0xE8,
    Tween = 0xE9,
    CancelTimer = 0xEA,
    IsTimerActive = 0xEB,

    // Particles.
    ParticleConfig = 0xEC,
    EmitParticles = 0xED,
    DrawParticles = 0xEE,
    ClearParticles = 0xEF,
    GetParticleCount = 0xF0,

    FindPath = 0xF1,

    // Named actions.
    BindAction = 0xF2,
    IsActionPressed = 0xF3,
    IsActionJustPressed = 0xF4,
    IsActionJustReleased = 0xF5,
    IsActionReleased = 0xF6,
}

pub const BUILTIN_FUNCTION_BYTECODE_COUNT: usize =
    (BuiltinFunctionBytecode::IsActionReleased as usize) + 1;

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
