/// How drawings mix with what is already drawn (`APICA::SetBlendMode`), the builtin
/// enumeration `APICA::BlendMode`. An enumeration is a `uint` at runtime.
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ApicaBlendMode {
    /// Covers what is below, according to the alpha.
    #[default]
    Alpha = 1,
    /// Adds its light to what is below: glows, fire, lasers.
    Additive = 2,
    /// Removes its light from what is below: shadows, smoke, negatives.
    Subtract = 3,
}

/// Every blend mode, the members of the builtin enumeration `APICA::BlendMode`.
pub const ALL_BLEND_MODES: &[ApicaBlendMode] =
    &[ApicaBlendMode::Alpha, ApicaBlendMode::Additive, ApicaBlendMode::Subtract];

impl ApicaBlendMode {
    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        ALL_BLEND_MODES.iter().copied().find(|m| *m as u64 == value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_mode_values() {
        assert_eq!(ApicaBlendMode::from_u64(1), Some(ApicaBlendMode::Alpha));
        assert_eq!(ApicaBlendMode::from_u64(3), Some(ApicaBlendMode::Subtract));
        assert_eq!(ApicaBlendMode::from_u64(0), None);
        assert_eq!(ApicaBlendMode::from_u64(4), None);
        assert_eq!(ApicaBlendMode::default(), ApicaBlendMode::Alpha);
        assert_eq!(format!("{:?}", ApicaBlendMode::Additive), "Additive");
    }
}
