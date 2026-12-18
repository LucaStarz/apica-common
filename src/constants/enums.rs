//! The builtin enumerations added in 0.14.0, `APICA::ScalingMode`… An enumeration is a `uint`
//! at runtime.
/// How the drawing area fills the window (`APICA::SetScalingMode`).
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaScalingMode {
    /// The whole area, as large as it fits, with bands around it.
    Fit = 0x0,
    /// The whole window, stretched.
    Stretch = 0x1,
    /// The largest whole multiple of the area that fits (pixel art).
    Integer = 0x2,
}

impl ApicaScalingMode {
    /// Every member, with its name in source code.
    pub const ALL: &[(&str, Self)] = &[
        ("Fit", Self::Fit),
        ("Stretch", Self::Stretch),
        ("Integer", Self::Integer),
    ];

    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        Self::ALL.iter().map(|&(_, member)| member).find(|member| *member as u64 == value)
    }
}

/// Shapes of the mouse cursor (`APICA::SetCursor`).
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaCursorShape {
    Default = 0x0,
    Pointer = 0x1,
    Text = 0x2,
    Crosshair = 0x3,
    Move = 0x4,
    ResizeHorizontal = 0x5,
    ResizeVertical = 0x6,
    NotAllowed = 0x7,
    Wait = 0x8,
}

impl ApicaCursorShape {
    /// Every member, with its name in source code.
    pub const ALL: &[(&str, Self)] = &[
        ("Default", Self::Default),
        ("Pointer", Self::Pointer),
        ("Text", Self::Text),
        ("Crosshair", Self::Crosshair),
        ("Move", Self::Move),
        ("ResizeHorizontal", Self::ResizeHorizontal),
        ("ResizeVertical", Self::ResizeVertical),
        ("NotAllowed", Self::NotAllowed),
        ("Wait", Self::Wait),
    ];

    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        Self::ALL.iter().map(|&(_, member)| member).find(|member| *member as u64 == value)
    }
}

/// What the user used last (`APICA::GetLastInputDevice`).
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaInputDevice {
    Keyboard = 0x0,
    Mouse = 0x1,
    Gamepad = 0x2,
}

impl ApicaInputDevice {
    /// Every member, with its name in source code.
    pub const ALL: &[(&str, Self)] = &[
        ("Keyboard", Self::Keyboard),
        ("Mouse", Self::Mouse),
        ("Gamepad", Self::Gamepad),
    ];

    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        Self::ALL.iter().map(|&(_, member)| member).find(|member| *member as u64 == value)
    }
}

/// Kinds of `APICA::MessageBox`.
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaMessageBoxKind {
    Info = 0x0,
    Warning = 0x1,
    Error = 0x2,
    /// Asks a question: yes or no.
    Confirmation = 0x3,
}

impl ApicaMessageBoxKind {
    /// Every member, with its name in source code.
    pub const ALL: &[(&str, Self)] = &[
        ("Info", Self::Info),
        ("Warning", Self::Warning),
        ("Error", Self::Error),
        ("Confirmation", Self::Confirmation),
    ];

    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        Self::ALL.iter().map(|&(_, member)| member).find(|member| *member as u64 == value)
    }
}

/// Volume groups of the sounds (`APICA::SetGroupVolume`).
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaSoundGroup {
    /// The music, and the sounds put in the group.
    Music = 0x0,
    /// Every sound, unless put in another group.
    Effects = 0x1,
    Voice = 0x2,
}

impl ApicaSoundGroup {
    /// Every member, with its name in source code.
    pub const ALL: &[(&str, Self)] = &[
        ("Music", Self::Music),
        ("Effects", Self::Effects),
        ("Voice", Self::Voice),
    ];

    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        Self::ALL.iter().map(|&(_, member)| member).find(|member| *member as u64 == value)
    }
}

/// Shapes of the waves of `APICA::PlayTone`.
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaWave {
    Sine = 0x0,
    Square = 0x1,
    Triangle = 0x2,
    Sawtooth = 0x3,
    Noise = 0x4,
}

impl ApicaWave {
    /// Every member, with its name in source code.
    pub const ALL: &[(&str, Self)] = &[
        ("Sine", Self::Sine),
        ("Square", Self::Square),
        ("Triangle", Self::Triangle),
        ("Sawtooth", Self::Sawtooth),
        ("Noise", Self::Noise),
    ];

    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        Self::ALL.iter().map(|&(_, member)| member).find(|member| *member as u64 == value)
    }
}

/// Effects on every sound and music (`APICA::SetAudioEffect`).
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaAudioEffect {
    NoEffect = 0x0,
    /// Muffles the high sounds.
    LowPass = 0x1,
    Echo = 0x2,
    Reverb = 0x3,
}

impl ApicaAudioEffect {
    /// Every member, with its name in source code.
    pub const ALL: &[(&str, Self)] = &[
        ("NoEffect", Self::NoEffect),
        ("LowPass", Self::LowPass),
        ("Echo", Self::Echo),
        ("Reverb", Self::Reverb),
    ];

    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        Self::ALL.iter().map(|&(_, member)| member).find(|member| *member as u64 == value)
    }
}

/// The four directions.
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaDirection {
    Up = 0x0,
    Right = 0x1,
    Down = 0x2,
    Left = 0x3,
}

impl ApicaDirection {
    /// Every member, with its name in source code.
    pub const ALL: &[(&str, Self)] = &[
        ("Up", Self::Up),
        ("Right", Self::Right),
        ("Down", Self::Down),
        ("Left", Self::Left),
    ];

    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        Self::ALL.iter().map(|&(_, member)| member).find(|member| *member as u64 == value)
    }
}

/// Days of the week, from Monday (1) to Sunday (7).
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaWeekday {
    Monday = 0x1,
    Tuesday = 0x2,
    Wednesday = 0x3,
    Thursday = 0x4,
    Friday = 0x5,
    Saturday = 0x6,
    Sunday = 0x7,
}

impl ApicaWeekday {
    /// Every member, with its name in source code.
    pub const ALL: &[(&str, Self)] = &[
        ("Monday", Self::Monday),
        ("Tuesday", Self::Tuesday),
        ("Wednesday", Self::Wednesday),
        ("Thursday", Self::Thursday),
        ("Friday", Self::Friday),
        ("Saturday", Self::Saturday),
        ("Sunday", Self::Sunday),
    ];

    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        Self::ALL.iter().map(|&(_, member)| member).find(|member| *member as u64 == value)
    }
}

/// Months, from January (1) to December (12).
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaMonth {
    January = 0x1,
    February = 0x2,
    March = 0x3,
    April = 0x4,
    May = 0x5,
    June = 0x6,
    July = 0x7,
    August = 0x8,
    September = 0x9,
    October = 0xA,
    November = 0xB,
    December = 0xC,
}

impl ApicaMonth {
    /// Every member, with its name in source code.
    pub const ALL: &[(&str, Self)] = &[
        ("January", Self::January),
        ("February", Self::February),
        ("March", Self::March),
        ("April", Self::April),
        ("May", Self::May),
        ("June", Self::June),
        ("July", Self::July),
        ("August", Self::August),
        ("September", Self::September),
        ("October", Self::October),
        ("November", Self::November),
        ("December", Self::December),
    ];

    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        Self::ALL.iter().map(|&(_, member)| member).find(|member| *member as u64 == value)
    }
}

/// Named colours, `0xAARRGGBB`: their members are `builtin<color>` values.
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaColor {
    White = 0xFFFFFFFF,
    Black = 0xFF000000,
    Transparent = 0x0,
    Gray = 0xFF808080,
    LightGray = 0xFFC0C0C0,
    DarkGray = 0xFF404040,
    Red = 0xFFFF0000,
    Green = 0xFF00FF00,
    Blue = 0xFF0000FF,
    Yellow = 0xFFFFFF00,
    Cyan = 0xFF00FFFF,
    Magenta = 0xFFFF00FF,
    Orange = 0xFFFFA500,
    Purple = 0xFF800080,
    Pink = 0xFFFFC0CB,
    Brown = 0xFF8B4513,
    DarkRed = 0xFF8B0000,
    DarkGreen = 0xFF006400,
    DarkBlue = 0xFF00008B,
    Navy = 0xFF000080,
    Teal = 0xFF008080,
    Olive = 0xFF808000,
    Maroon = 0xFF800000,
    Lime = 0xFF32CD32,
    Gold = 0xFFFFD700,
    Beige = 0xFFF5F5DC,
    SkyBlue = 0xFF87CEEB,
    Violet = 0xFFEE82EE,
    Indigo = 0xFF4B0082,
    Coral = 0xFFFF7F50,
    Salmon = 0xFFFA8072,
    Turquoise = 0xFF40E0D0,
    Crimson = 0xFFDC143C,
    Mint = 0xFF98FF98,
    Lavender = 0xFFE6E6FA,
    Cream = 0xFFFFFDD0,
    PastelRed = 0xFFFFB3BA,
    PastelOrange = 0xFFFFDFBA,
    PastelYellow = 0xFFFFFFBA,
    PastelGreen = 0xFFBAFFC9,
    PastelBlue = 0xFFBAE1FF,
    PastelPurple = 0xFFD7BAFF,
    PastelPink = 0xFFFFC8DD,
}

impl ApicaColor {
    /// Every member, with its name in source code.
    pub const ALL: &[(&str, Self)] = &[
        ("WHITE", Self::White),
        ("BLACK", Self::Black),
        ("TRANSPARENT", Self::Transparent),
        ("GRAY", Self::Gray),
        ("LIGHT_GRAY", Self::LightGray),
        ("DARK_GRAY", Self::DarkGray),
        ("RED", Self::Red),
        ("GREEN", Self::Green),
        ("BLUE", Self::Blue),
        ("YELLOW", Self::Yellow),
        ("CYAN", Self::Cyan),
        ("MAGENTA", Self::Magenta),
        ("ORANGE", Self::Orange),
        ("PURPLE", Self::Purple),
        ("PINK", Self::Pink),
        ("BROWN", Self::Brown),
        ("DARK_RED", Self::DarkRed),
        ("DARK_GREEN", Self::DarkGreen),
        ("DARK_BLUE", Self::DarkBlue),
        ("NAVY", Self::Navy),
        ("TEAL", Self::Teal),
        ("OLIVE", Self::Olive),
        ("MAROON", Self::Maroon),
        ("LIME", Self::Lime),
        ("GOLD", Self::Gold),
        ("BEIGE", Self::Beige),
        ("SKY_BLUE", Self::SkyBlue),
        ("VIOLET", Self::Violet),
        ("INDIGO", Self::Indigo),
        ("CORAL", Self::Coral),
        ("SALMON", Self::Salmon),
        ("TURQUOISE", Self::Turquoise),
        ("CRIMSON", Self::Crimson),
        ("MINT", Self::Mint),
        ("LAVENDER", Self::Lavender),
        ("CREAM", Self::Cream),
        ("PASTEL_RED", Self::PastelRed),
        ("PASTEL_ORANGE", Self::PastelOrange),
        ("PASTEL_YELLOW", Self::PastelYellow),
        ("PASTEL_GREEN", Self::PastelGreen),
        ("PASTEL_BLUE", Self::PastelBlue),
        ("PASTEL_PURPLE", Self::PastelPurple),
        ("PASTEL_PINK", Self::PastelPink),
    ];

    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        Self::ALL.iter().map(|&(_, member)| member).find(|member| *member as u64 == value)
    }
}

/// A builtin enumeration: its name in source code and its members.
pub struct BuiltinEnum {
    pub name: &'static str,
    pub members: fn() -> Vec<(&'static str, u64)>,
}

/// The enumerations of this module.
pub const BUILTIN_ENUMS: &[BuiltinEnum] = &[
    BuiltinEnum { name: "APICA::ScalingMode", members: || ApicaScalingMode::ALL.iter().map(|&(n, m)| (n, m as u64)).collect() },
    BuiltinEnum { name: "APICA::CursorShape", members: || ApicaCursorShape::ALL.iter().map(|&(n, m)| (n, m as u64)).collect() },
    BuiltinEnum { name: "APICA::InputDevice", members: || ApicaInputDevice::ALL.iter().map(|&(n, m)| (n, m as u64)).collect() },
    BuiltinEnum { name: "APICA::MessageBoxKind", members: || ApicaMessageBoxKind::ALL.iter().map(|&(n, m)| (n, m as u64)).collect() },
    BuiltinEnum { name: "APICA::SoundGroup", members: || ApicaSoundGroup::ALL.iter().map(|&(n, m)| (n, m as u64)).collect() },
    BuiltinEnum { name: "APICA::Wave", members: || ApicaWave::ALL.iter().map(|&(n, m)| (n, m as u64)).collect() },
    BuiltinEnum { name: "APICA::AudioEffect", members: || ApicaAudioEffect::ALL.iter().map(|&(n, m)| (n, m as u64)).collect() },
    BuiltinEnum { name: "APICA::Direction", members: || ApicaDirection::ALL.iter().map(|&(n, m)| (n, m as u64)).collect() },
    BuiltinEnum { name: "APICA::Weekday", members: || ApicaWeekday::ALL.iter().map(|&(n, m)| (n, m as u64)).collect() },
    BuiltinEnum { name: "APICA::Month", members: || ApicaMonth::ALL.iter().map(|&(n, m)| (n, m as u64)).collect() },
    BuiltinEnum { name: "APICA::Color", members: || ApicaColor::ALL.iter().map(|&(n, m)| (n, m as u64)).collect() },
];

/// Name of `APICA::Color`, whose members are colours rather than enumeration values.
pub const COLOR_ENUM_NAME: &str = "APICA::Color";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn members_are_found_by_value() {
        assert_eq!(ApicaWeekday::from_u64(7), Some(ApicaWeekday::Sunday));
        assert_eq!(ApicaMonth::from_u64(0), None);
        assert_eq!(ApicaColor::from_u64(0xFFFF_0000), Some(ApicaColor::Red));
        for builtin in BUILTIN_ENUMS {
            let members = (builtin.members)();
            assert!(!members.is_empty(), "{}", builtin.name);
        }
    }
}
