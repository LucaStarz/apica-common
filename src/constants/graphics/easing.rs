/// How a value goes from its start to its end (`APICA::Tween`), the builtin enumeration
/// `APICA::Easing`. An enumeration is a `uint` at runtime.
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaEasing {
    /// The same speed all along.
    Linear = 1,
    /// Slow start, like `APICA::EaseIn`.
    EaseIn = 2,
    /// Slow end, like `APICA::EaseOut`.
    EaseOut = 3,
    /// Slow start and slow end, like `APICA::EaseInOut`.
    EaseInOut = 4,
    /// Goes a little past the end, then comes back.
    Back = 5,
    /// Bounces on the end like a ball.
    Bounce = 6,
    /// Swings around the end like a spring.
    Elastic = 7,
}

/// Every easing, the members of the builtin enumeration `APICA::Easing`.
pub const ALL_EASINGS: &[ApicaEasing] = &[
    ApicaEasing::Linear,
    ApicaEasing::EaseIn,
    ApicaEasing::EaseOut,
    ApicaEasing::EaseInOut,
    ApicaEasing::Back,
    ApicaEasing::Bounce,
    ApicaEasing::Elastic,
];

impl ApicaEasing {
    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        ALL_EASINGS.iter().copied().find(|e| *e as u64 == value)
    }

    /// Share of the way done at the time `t`, both from 0 to 1 (`Back` and `Elastic` go past
    /// it). `t` is clamped.
    pub fn apply(self, t: f64) -> f64 {
        let t = if t.is_nan() { t } else { t.clamp(0.0, 1.0) };
        match self {
            Self::Linear => t,
            Self::EaseIn => t * t * t,
            Self::EaseOut => 1.0 - (1.0 - t).powi(3),
            Self::EaseInOut if t < 0.5 => 4.0 * t * t * t,
            Self::EaseInOut => 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0,
            Self::Back => {
                const OVERSHOOT: f64 = 1.70158;
                let rest = t - 1.0;
                1.0 + (OVERSHOOT + 1.0) * rest.powi(3) + OVERSHOOT * rest.powi(2)
            }
            Self::Bounce => {
                const HEIGHT: f64 = 7.5625;
                const STEPS: f64 = 2.75;
                let (middle, floor) = if t < 1.0 / STEPS {
                    (0.0, 0.0)
                } else if t < 2.0 / STEPS {
                    (1.5, 0.75)
                } else if t < 2.5 / STEPS {
                    (2.25, 0.9375)
                } else {
                    (2.625, 0.984_375)
                };
                HEIGHT * (t - middle / STEPS).powi(2) + floor
            }
            Self::Elastic if t == 0.0 || t == 1.0 => t,
            Self::Elastic => {
                let turn = 2.0 * std::f64::consts::PI / 3.0;
                1.0 + 2f64.powf(-10.0 * t) * ((t * 10.0 - 0.75) * turn).sin()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easings_go_from_the_start_to_the_end() {
        for &easing in ALL_EASINGS {
            assert_eq!(ApicaEasing::from_u64(easing as u64), Some(easing));
            assert!(easing.apply(-1.0).abs() < 1e-9, "{easing:?}");
            assert!((easing.apply(2.0) - 1.0).abs() < 1e-9, "{easing:?}");
        }
        assert_eq!(ApicaEasing::from_u64(0), None);
        assert_eq!(ApicaEasing::from_u64(8), None);
        assert_eq!(ApicaEasing::EaseInOut.apply(0.5), 0.5);
        assert!(ApicaEasing::Back.apply(0.6) > 1.0);
    }
}
