use std::borrow::Cow;

pub const BYTECODE_VERSION: u64 = 6;
pub const MAX_STRING_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_TYPE_DEPTH: usize = 32;
pub const MAX_TYPE_CHILDREN: usize = u8::MAX as usize;

/// Bit of the version, the first 8 bytes of a file, that tells that what follows is compressed:
///
/// ```text
/// <u64 version | COMPRESSED> <u32 length> <what follows the version, `length` bytes, deflated>
/// ```
const COMPRESSED: u64 = 1 << 63;
const VERSION_BYTES: usize = size_of::<u64>();
const LENGTH_BYTES: usize = size_of::<u32>();
/// The most bytes that a compressed file can hold, so that a small one cannot fill the memory.
const MAX_EXPANDED_BYTES: usize = 256 * 1024 * 1024;
const COMPRESSION_LEVEL: u8 = 9;

/// The bytecode file compressed, or as it is when that does not make it smaller.
pub fn compress(bytecode: Vec<u8>) -> Vec<u8> {
    let Some((version, rest)) = bytecode.split_first_chunk::<VERSION_BYTES>() else {
        return bytecode;
    };
    let version = u64::from_le_bytes(*version);
    if version & COMPRESSED != 0 || rest.len() > MAX_EXPANDED_BYTES {
        return bytecode;
    }
    let deflated = miniz_oxide::deflate::compress_to_vec(rest, COMPRESSION_LEVEL);
    if deflated.len() + LENGTH_BYTES >= rest.len() {
        return bytecode;
    }
    let mut file = (version | COMPRESSED).to_le_bytes().to_vec();
    file.extend_from_slice(&(rest.len() as u32).to_le_bytes());
    file.extend_from_slice(&deflated);
    file
}

/// The bytecode file as it was before `compress`. `None` when it is damaged.
pub fn expand(file: &[u8]) -> Option<Cow<'_, [u8]>> {
    let Some((version, rest)) = file.split_first_chunk::<VERSION_BYTES>() else {
        return Some(Cow::Borrowed(file));
    };
    let version = u64::from_le_bytes(*version);
    if version & COMPRESSED == 0 {
        return Some(Cow::Borrowed(file));
    }
    let mut bytecode = (version & !COMPRESSED).to_le_bytes().to_vec();
    // The rest of a later version is its own affair: its number tells it is not supported.
    if version & !COMPRESSED > BYTECODE_VERSION {
        return Some(Cow::Owned(bytecode));
    }
    let (length, deflated) = rest.split_first_chunk::<LENGTH_BYTES>()?;
    let length = u32::from_le_bytes(*length) as usize;
    if length > MAX_EXPANDED_BYTES {
        return None;
    }
    let expanded = miniz_oxide::inflate::decompress_to_vec_with_limit(deflated, length).ok()?;
    if expanded.len() != length {
        return None;
    }
    bytecode.extend_from_slice(&expanded);
    Some(Cow::Owned(bytecode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compressed_files_are_read_back() {
        let file = |length: usize| {
            let mut file = BYTECODE_VERSION.to_le_bytes().to_vec();
            file.extend((0..length).map(|i| (i % 7) as u8));
            file
        };
        let long = file(1000);
        let compressed = compress(long.clone());
        assert!(compressed.len() < 100);
        assert_eq!(expand(&compressed).as_deref(), Some(&long[..]));
        assert_eq!(compress(compressed.clone()), compressed);
        // Too short to gain anything, or not even a file.
        for short in [file(3), Vec::new(), vec![1, 2, 3]] {
            assert_eq!(compress(short.clone()), short);
            assert_eq!(expand(&short).as_deref(), Some(&short[..]));
        }
        // Damaged: cut, or longer than it says.
        assert_eq!(expand(&compressed[..compressed.len() - 4]), None);
        assert_eq!(expand(&compressed[..10]), None);
        let mut wrong = compressed.clone();
        wrong[8] ^= 1;
        assert_eq!(expand(&wrong), None);
        // A later version keeps its number.
        let mut later = compressed;
        later[0] = BYTECODE_VERSION as u8 + 1;
        assert_eq!(expand(&later).as_deref(), Some(&(BYTECODE_VERSION + 1).to_le_bytes()[..]));
    }
}
