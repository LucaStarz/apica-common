//! Numbers read from a text.

/// Splits an optional `0x`, `0o` or `0b` prefix (any case) off `digits`.
pub fn split_radix(digits: &str) -> (u32, &str) {
    let lower = digits.get(..2).map(str::to_ascii_lowercase);
    match lower.as_deref() {
        Some("0x") => (16, &digits[2..]),
        Some("0o") => (8, &digits[2..]),
        Some("0b") => (2, &digits[2..]),
        _ => (10, digits),
    }
}

/// Unsigned magnitude of `digits` (prefix allowed, no sign).
pub fn parse_magnitude(digits: &str) -> Option<u64> {
    let (radix, digits) = split_radix(digits);
    // `from_str_radix` would accept a sign here.
    if !digits.starts_with(|c: char| c.is_ascii_alphanumeric()) {
        return None;
    }
    u64::from_str_radix(digits, radix).ok()
}

/// `APICA::ParseInt`: decimal, or `0x`, `0o`, `0b` prefixed, with an optional sign.
pub fn parse_int(text: &str) -> Option<i64> {
    let text = text.trim();
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let magnitude = parse_magnitude(digits)?;
    if negative {
        if magnitude > 1u64 << 63 {
            return None;
        }
        Some((magnitude as i64).wrapping_neg())
    } else {
        i64::try_from(magnitude).ok()
    }
}

/// `APICA::ParseUint`: like `parse_int`, `-` refused.
pub fn parse_uint(text: &str) -> Option<u64> {
    let text = text.trim();
    parse_magnitude(text.strip_prefix('+').unwrap_or(text))
}

/// `APICA::ParseFloat`: a finite decimal number (`1.5`, `-2`, `3e8`).
pub fn parse_float(text: &str) -> Option<f64> {
    let text = text.trim();
    if text.is_empty() || text.chars().any(|c| c.is_ascii_alphabetic() && !matches!(c, 'e' | 'E')) {
        return None;
    }
    text.parse::<f64>().ok().filter(|v| v.is_finite())
}
