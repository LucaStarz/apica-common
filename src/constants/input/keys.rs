#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaKey {
    A = 1,
    B = 2,
    C = 3,
    D = 4,
    E = 5,
    F = 6,
    G = 7,
    H = 8,
    I = 9,
    J = 10,
    K = 11,
    L = 12,
    M = 13,
    N = 14,
    O = 15,
    P = 16,
    Q = 17,
    R = 18,
    S = 19,
    T = 20,
    U = 21,
    V = 22,
    W = 23,
    X = 24,
    Y = 25,
    Z = 26,

    Digit0 = 27,
    Digit1 = 28,
    Digit2 = 29,
    Digit3 = 30,
    Digit4 = 31,
    Digit5 = 32,
    Digit6 = 33,
    Digit7 = 34,
    Digit8 = 35,
    Digit9 = 36,

    Up = 37,
    Down = 38,
    Left = 39,
    Right = 40,

    Space = 41,
    Enter = 42,
    Escape = 43,
    Tab = 44,
    Backspace = 45,
    LeftShift = 46,
    RightShift = 47,
    LeftCtrl = 48,
    RightCtrl = 49,
    LeftAlt = 50,
    RightAlt = 51,

    F1 = 52,
    F2 = 53,
    F3 = 54,
    F4 = 55,
    F5 = 56,
    F6 = 57,
    F7 = 58,
    F8 = 59,
    F9 = 60,
    F10 = 61,
    F11 = 62,
    F12 = 63,
}

/// Every key, the members of the builtin enumeration `APICA::Key`.
pub const ALL_KEYS: &[ApicaKey] = &[
    ApicaKey::A,
    ApicaKey::B,
    ApicaKey::C,
    ApicaKey::D,
    ApicaKey::E,
    ApicaKey::F,
    ApicaKey::G,
    ApicaKey::H,
    ApicaKey::I,
    ApicaKey::J,
    ApicaKey::K,
    ApicaKey::L,
    ApicaKey::M,
    ApicaKey::N,
    ApicaKey::O,
    ApicaKey::P,
    ApicaKey::Q,
    ApicaKey::R,
    ApicaKey::S,
    ApicaKey::T,
    ApicaKey::U,
    ApicaKey::V,
    ApicaKey::W,
    ApicaKey::X,
    ApicaKey::Y,
    ApicaKey::Z,
    ApicaKey::Digit0,
    ApicaKey::Digit1,
    ApicaKey::Digit2,
    ApicaKey::Digit3,
    ApicaKey::Digit4,
    ApicaKey::Digit5,
    ApicaKey::Digit6,
    ApicaKey::Digit7,
    ApicaKey::Digit8,
    ApicaKey::Digit9,
    ApicaKey::Up,
    ApicaKey::Down,
    ApicaKey::Left,
    ApicaKey::Right,
    ApicaKey::Space,
    ApicaKey::Enter,
    ApicaKey::Escape,
    ApicaKey::Tab,
    ApicaKey::Backspace,
    ApicaKey::LeftShift,
    ApicaKey::RightShift,
    ApicaKey::LeftCtrl,
    ApicaKey::RightCtrl,
    ApicaKey::LeftAlt,
    ApicaKey::RightAlt,
    ApicaKey::F1,
    ApicaKey::F2,
    ApicaKey::F3,
    ApicaKey::F4,
    ApicaKey::F5,
    ApicaKey::F6,
    ApicaKey::F7,
    ApicaKey::F8,
    ApicaKey::F9,
    ApicaKey::F10,
    ApicaKey::F11,
    ApicaKey::F12,
];

impl ApicaKey {
    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        ALL_KEYS.iter().copied().find(|k| *k as u64 == value)
    }

    /// The letter of the key on a QWERTY keyboard, `None` for another key.
    pub fn letter(self) -> Option<char> {
        let value = self as u64;
        (value <= Self::Z as u64).then(|| char::from(b'A' + (value - Self::A as u64) as u8))
    }

    /// Name to show to the user (`APICA::GetKeyName`): letters are those of a QWERTY
    /// keyboard, the system gives the ones of the user's when it knows them.
    pub fn name(self) -> String {
        if let Some(letter) = self.letter() {
            return letter.to_string();
        }
        let name = match self {
            Self::LeftShift => "Left Shift",
            Self::RightShift => "Right Shift",
            Self::LeftCtrl => "Left Ctrl",
            Self::RightCtrl => "Right Ctrl",
            Self::LeftAlt => "Left Alt",
            Self::RightAlt => "Right Alt",
            other => {
                let name = format!("{other:?}");
                return name.strip_prefix("Digit").unwrap_or(&name).to_string();
            }
        };
        name.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_values_and_names() {
        assert_eq!(ApicaKey::from_u64(1), Some(ApicaKey::A));
        assert_eq!(ApicaKey::from_u64(63), Some(ApicaKey::F12));
        assert_eq!(ApicaKey::from_u64(0), None);
        assert_eq!(ApicaKey::from_u64(64), None);
        let names: Vec<String> =
            [ApicaKey::A, ApicaKey::Z, ApicaKey::Digit7, ApicaKey::Up, ApicaKey::LeftShift, ApicaKey::F12]
                .iter()
                .map(|k| k.name())
                .collect();
        assert_eq!(names, ["A", "Z", "7", "Up", "Left Shift", "F12"]);
        // No two keys have the same name.
        let all: std::collections::HashSet<String> = ALL_KEYS.iter().map(|k| k.name()).collect();
        assert_eq!(all.len(), ALL_KEYS.len());
    }
}
