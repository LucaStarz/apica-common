use crate::values::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InternalError {
    OutOfMemory,
    WriteFailed,
    LimitExceeded,
    UndefinedOperation,
    ZeroDivisionOperation,
    UndefinedNegativeOperation,
}

#[inline]
pub fn boolean_state(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Integer(v) => v.unwrap_or(0) != 0,
        Value::UnsignedInteger(v) => v.unwrap_or(0) != 0,
        Value::Float(v) => v.unwrap_or(0.0) != 0.0,
        Value::Boolean(v) => v.unwrap_or(false),
        Value::Character(v) => v.unwrap_or(0) != 0,
        Value::String(v) => v.as_deref().is_some_and(|s| !s.is_empty()),
        Value::Error(e) => e.name.is_some(),
        Value::Type(_) => true,
        Value::Reference(r) => r.index.is_some(),
        Value::List(l) => l.items.as_ref().is_some_and(|items| !items.is_empty()),
        Value::Dict(d) => d.entries.as_ref().is_some_and(|entries| !entries.is_empty()),
        Value::Function(f) => f.address.is_some(),
        Value::Struct(s) => s.fields.is_some(),
        Value::Set(s) => s.items.as_ref().is_some_and(|items| !items.is_empty()),
    }
}

pub mod chars {
    #[inline]
    pub fn character_to_utf8(cp: u32, buffer: &mut [u8; 4]) -> &str {
        if let Some(ch) = char::from_u32(cp) {
            ch.encode_utf8(buffer)
        } else {
            "\u{FFFD}"
        }
    }

    #[inline]
    pub fn count_utf8_codepoints(text: &str) -> usize {
        text.chars().count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_helpers_work() {
        let mut buf = [0u8; 4];
        assert_eq!(chars::character_to_utf8(0x20AC, &mut buf), "€");
        assert_eq!(chars::count_utf8_codepoints("const héllo = 42;"), 17);
    }
}