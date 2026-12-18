/// Where `APICA::DisplayTextAlignedAt` puts each line from its `x`, the builtin
/// enumeration `APICA::TextAlign`. An enumeration is a `uint` at runtime.
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaTextAlign {
    /// Lines start at `x`.
    Left = 1,
    /// Lines are centred on `x`.
    Center = 2,
    /// Lines end at `x`.
    Right = 3,
}

/// Every alignment, the members of the builtin enumeration `APICA::TextAlign`.
pub const ALL_TEXT_ALIGNS: &[ApicaTextAlign] =
    &[ApicaTextAlign::Left, ApicaTextAlign::Center, ApicaTextAlign::Right];

impl ApicaTextAlign {
    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        ALL_TEXT_ALIGNS.iter().copied().find(|a| *a as u64 == value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_align_values() {
        assert_eq!(ApicaTextAlign::from_u64(1), Some(ApicaTextAlign::Left));
        assert_eq!(ApicaTextAlign::from_u64(3), Some(ApicaTextAlign::Right));
        assert_eq!(ApicaTextAlign::from_u64(0), None);
        assert_eq!(ApicaTextAlign::from_u64(4), None);
        assert_eq!(format!("{:?}", ApicaTextAlign::Center), "Center");
    }
}
