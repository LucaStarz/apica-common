/// Hour format of the system, the builtin enumeration `APICA::HourFormat`. An
/// enumeration is a `uint` at runtime: the value is the number of hours shown.
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaHourFormat {
    H12 = 12,
    H24 = 24,
}

pub const ALL_HOUR_FORMATS: &[ApicaHourFormat] = &[ApicaHourFormat::H12, ApicaHourFormat::H24];

impl ApicaHourFormat {
    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        ALL_HOUR_FORMATS.iter().copied().find(|f| *f as u64 == value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hour_format_values() {
        assert_eq!(ApicaHourFormat::from_u64(12), Some(ApicaHourFormat::H12));
        assert_eq!(ApicaHourFormat::from_u64(24), Some(ApicaHourFormat::H24));
        assert_eq!(ApicaHourFormat::from_u64(0), None);
        assert_eq!(format!("{:?}", ApicaHourFormat::H12), "H12");
    }
}
