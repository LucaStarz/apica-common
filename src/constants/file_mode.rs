/// How `APICA::OpenFile` opens a file, the builtin enumeration `APICA::FileMode`. An
/// enumeration is a `uint` at runtime.
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApicaFileMode {
    /// Reads an existing file.
    Read = 1,
    /// Writes a file, created if missing and emptied otherwise.
    Overwrite = 2,
    /// Writes at the end of a file, created if missing.
    Append = 3,
    /// Writes a new file: fails if it already exists.
    CreateNew = 4,
    /// Reads and writes a file, created if missing and kept otherwise.
    ReadWrite = 5,
}

/// Every file mode, the members of the builtin enumeration `APICA::FileMode`.
pub const ALL_FILE_MODES: &[ApicaFileMode] = &[
    ApicaFileMode::Read,
    ApicaFileMode::Overwrite,
    ApicaFileMode::Append,
    ApicaFileMode::CreateNew,
    ApicaFileMode::ReadWrite,
];

impl ApicaFileMode {
    #[inline]
    pub fn from_u64(value: u64) -> Option<Self> {
        ALL_FILE_MODES.iter().copied().find(|m| *m as u64 == value)
    }

    /// Whether a file opened in this mode can be read.
    #[inline]
    pub const fn can_read(self) -> bool {
        matches!(self, Self::Read | Self::ReadWrite)
    }

    /// Whether a file opened in this mode can be written.
    #[inline]
    pub const fn can_write(self) -> bool {
        !matches!(self, Self::Read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_mode_values() {
        assert_eq!(ApicaFileMode::from_u64(1), Some(ApicaFileMode::Read));
        assert_eq!(ApicaFileMode::from_u64(5), Some(ApicaFileMode::ReadWrite));
        assert_eq!(ApicaFileMode::from_u64(0), None);
        assert_eq!(ApicaFileMode::from_u64(6), None);
        assert!(ApicaFileMode::Read.can_read() && !ApicaFileMode::Read.can_write());
        assert!(!ApicaFileMode::Append.can_read() && ApicaFileMode::Append.can_write());
        assert!(ApicaFileMode::ReadWrite.can_read() && ApicaFileMode::ReadWrite.can_write());
        assert_eq!(format!("{:?}", ApicaFileMode::CreateNew), "CreateNew");
    }
}
