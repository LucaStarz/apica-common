//! Parameters an application gives to its shaders (`APICA::SetShaderFloat`,
//! `APICA::SetShaderColor`).

/// Numbers a shader can read: indices 0 to 15.
pub const SHADER_FLOAT_COUNT: u64 = 16;
/// Colours a shader can read: indices 0 to 7.
pub const SHADER_COLOR_COUNT: u64 = 8;
