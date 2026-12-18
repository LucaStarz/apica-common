/// Mouse button, the builtin enumeration `APICA::MouseButton`. An enumeration is a
/// `uint` at runtime.
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaMouseButton {
    Left = 1,
    Right = 2,
    Middle = 3,
    Back = 4,
    Forward = 5,
}

/// Every mouse button, the members of the builtin enumeration `APICA::MouseButton`.
pub const ALL_MOUSE_BUTTONS: &[ApicaMouseButton] = &[
    ApicaMouseButton::Left,
    ApicaMouseButton::Right,
    ApicaMouseButton::Middle,
    ApicaMouseButton::Back,
    ApicaMouseButton::Forward,
];

impl ApicaMouseButton {
    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        ALL_MOUSE_BUTTONS.iter().copied().find(|b| *b as u64 == value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_button_values() {
        assert_eq!(ApicaMouseButton::from_u64(1), Some(ApicaMouseButton::Left));
        assert_eq!(ApicaMouseButton::from_u64(5), Some(ApicaMouseButton::Forward));
        assert_eq!(ApicaMouseButton::from_u64(0), None);
        assert_eq!(ApicaMouseButton::from_u64(6), None);
        assert_eq!(format!("{:?}", ApicaMouseButton::Middle), "Middle");
    }
}
