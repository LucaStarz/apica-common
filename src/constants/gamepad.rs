//! Gamepad buttons and axes, the builtin enumerations `APICA::GamepadButton` and
//! `APICA::GamepadAxis`. An enumeration is a `uint` at runtime.

/// A button of a gamepad, named after its place on the pad: `South` is the bottom
/// face button (A on Xbox pads, Cross on PlayStation pads).
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaGamepadButton {
    South = 1,
    East = 2,
    West = 3,
    North = 4,
    LeftBumper = 5,
    RightBumper = 6,
    LeftTrigger = 7,
    RightTrigger = 8,
    Select = 9,
    Start = 10,
    Guide = 11,
    LeftStick = 12,
    RightStick = 13,
    DpadUp = 14,
    DpadDown = 15,
    DpadLeft = 16,
    DpadRight = 17,
}

/// Every gamepad button, the members of `APICA::GamepadButton`.
pub const ALL_GAMEPAD_BUTTONS: &[ApicaGamepadButton] = &[
    ApicaGamepadButton::South,
    ApicaGamepadButton::East,
    ApicaGamepadButton::West,
    ApicaGamepadButton::North,
    ApicaGamepadButton::LeftBumper,
    ApicaGamepadButton::RightBumper,
    ApicaGamepadButton::LeftTrigger,
    ApicaGamepadButton::RightTrigger,
    ApicaGamepadButton::Select,
    ApicaGamepadButton::Start,
    ApicaGamepadButton::Guide,
    ApicaGamepadButton::LeftStick,
    ApicaGamepadButton::RightStick,
    ApicaGamepadButton::DpadUp,
    ApicaGamepadButton::DpadDown,
    ApicaGamepadButton::DpadLeft,
    ApicaGamepadButton::DpadRight,
];

impl ApicaGamepadButton {
    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        ALL_GAMEPAD_BUTTONS.iter().copied().find(|b| *b as u64 == value)
    }
}

/// An axis of a gamepad: sticks go from -1 (left, up) to 1 (right, down), triggers
/// from 0 (released) to 1.
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaGamepadAxis {
    LeftX = 1,
    LeftY = 2,
    RightX = 3,
    RightY = 4,
    LeftTrigger = 5,
    RightTrigger = 6,
}

/// Every gamepad axis, the members of `APICA::GamepadAxis`.
pub const ALL_GAMEPAD_AXES: &[ApicaGamepadAxis] = &[
    ApicaGamepadAxis::LeftX,
    ApicaGamepadAxis::LeftY,
    ApicaGamepadAxis::RightX,
    ApicaGamepadAxis::RightY,
    ApicaGamepadAxis::LeftTrigger,
    ApicaGamepadAxis::RightTrigger,
];

impl ApicaGamepadAxis {
    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        ALL_GAMEPAD_AXES.iter().copied().find(|a| *a as u64 == value)
    }
}

/// Most gamepads an application sees at once, numbered from 0.
pub const MAX_GAMEPADS: u64 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gamepad_values() {
        assert_eq!(ApicaGamepadButton::from_u64(1), Some(ApicaGamepadButton::South));
        assert_eq!(ApicaGamepadButton::from_u64(17), Some(ApicaGamepadButton::DpadRight));
        assert_eq!(ApicaGamepadButton::from_u64(0), None);
        assert_eq!(ApicaGamepadButton::from_u64(18), None);
        assert_eq!(ApicaGamepadAxis::from_u64(6), Some(ApicaGamepadAxis::RightTrigger));
        assert_eq!(ApicaGamepadAxis::from_u64(7), None);
        assert_eq!(format!("{:?}", ApicaGamepadButton::DpadUp), "DpadUp");
    }
}
