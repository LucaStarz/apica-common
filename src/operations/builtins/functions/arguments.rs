//! Reading the arguments of the builtin functions.

use crate::constants::errors;
use crate::results::{Element, Signal};
use crate::values::Value;

/// Red, green, blue and alpha.
pub type Rgba = (u8, u8, u8, u8);

/// Channels of an `0xAARRGGBB` colour.
#[inline]
pub const fn argb_channels(color: u32) -> Rgba {
    ((color >> 16) as u8, (color >> 8) as u8, color as u8, (color >> 24) as u8)
}

/// Argument `index` of `APICA::{func_name}`, as an `ArgumentError` when it is missing
/// (malformed bytecode) instead of a panic.
#[inline]
pub fn arg<'a>(args: &'a [Element], index: usize, func_name: &str) -> Result<&'a Element, Signal> {
    args.get(index).ok_or_else(|| {
        Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Missing argument #{} in `APICA::{func_name}`", index + 1),
        )
    })
}

#[inline]
pub fn extract_u64(el: &Element, func_name: &str) -> Result<u64, Signal> {
    match &el.value {
        Value::UnsignedInteger(Some(v)) => Ok(*v),
        Value::Integer(Some(v)) if *v >= 0 => Ok(*v as u64),
        Value::Boolean(Some(b)) => Ok(u64::from(*b)),
        Value::Character(Some(c)) => Ok(u64::from(*c)),
        _ => Err(Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Invalid unsigned integer argument in `APICA::{func_name}`"),
        )),
    }
}

#[inline]
pub fn extract_f64(el: &Element, func_name: &str) -> Result<f64, Signal> {
    match &el.value {
        Value::Float(Some(v)) => Ok(*v),
        Value::Integer(Some(v)) => Ok(*v as f64),
        Value::UnsignedInteger(Some(v)) => Ok(*v as f64),
        Value::Boolean(Some(b)) => Ok(f64::from(u8::from(*b))),
        Value::Character(Some(c)) => Ok(f64::from(*c)),
        _ => Err(Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Invalid float argument in `APICA::{func_name}`"),
        )),
    }
}

#[inline]
pub fn extract_str<'a>(el: &'a Element, func_name: &str) -> Result<&'a str, Signal> {
    match &el.value {
        Value::String(Some(s)) => Ok(s),
        _ => Err(Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Expected non-null string argument in `APICA::{func_name}`"),
        )),
    }
}

/// `0xAARRGGBB` colour argument of a drawing builtin.
pub fn extract_color(el: &Element, func_name: &str) -> Result<Rgba, Signal> {
    let color = extract_u64(el, func_name)?;
    let color = u32::try_from(color).map_err(|_| {
        Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Invalid color `{color:#X}` in `APICA::{func_name}`: expected 0xAARRGGBB"),
        )
    })?;
    Ok(argb_channels(color))
}

/// Opaque alpha of an `0xAARRGGBB` colour.
pub const OPAQUE: u64 = 0xFF00_0000;

/// A colour channel (`0` to `255`) of `APICA::RGBColor` / `RGBAColor`.
pub fn extract_channel(args: &[Element], index: usize, name: &str, func_name: &str) -> Result<u64, Signal> {
    let value = extract_u64(arg(args, index, func_name)?, func_name)?;
    if value > 0xFF {
        return Err(Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Invalid {name} `{value}` in `APICA::{func_name}`: expected 0 to 255"),
        ));
    }
    Ok(value)
}

/// A number given to a numeric builtin (`APICA::Abs`, `APICA::Min`…).
#[derive(Debug, Clone, Copy)]
pub enum Num {
    Int(i64),
    Uint(u64),
    Float(f64),
}

/// Kind of the result of a numeric builtin: `float` if an argument is a float, else
/// `int` if one is an int, else `uint` (the rule the compiler types them with).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumKind {
    Int,
    Uint,
    Float,
}

impl Num {
    fn from_element(el: &Element, func_name: &str) -> Result<Self, Signal> {
        match &el.value {
            Value::Integer(Some(v)) => Ok(Self::Int(*v)),
            Value::UnsignedInteger(Some(v)) => Ok(Self::Uint(*v)),
            Value::Float(Some(v)) => Ok(Self::Float(*v)),
            Value::Boolean(Some(b)) => Ok(Self::Uint(u64::from(*b))),
            Value::Character(Some(c)) => Ok(Self::Uint(u64::from(*c))),
            _ => Err(Signal::error(
                errors::ARGUMENT_ERROR,
                format!("Expected a non-null number in `APICA::{func_name}`"),
            )),
        }
    }

    fn kind_of(nums: &[Self]) -> NumKind {
        if nums.iter().any(|n| matches!(n, Self::Float(_))) {
            NumKind::Float
        } else if nums.iter().any(|n| matches!(n, Self::Int(_))) {
            NumKind::Int
        } else {
            NumKind::Uint
        }
    }

    pub(super) fn as_f64(self) -> f64 {
        match self {
            Self::Int(v) => v as f64,
            Self::Uint(v) => v as f64,
            Self::Float(v) => v,
        }
    }

    /// Wraps like the arithmetic operators for a `uint` above `i64::MAX`.
    pub(super) fn as_i64(self) -> i64 {
        match self {
            Self::Int(v) => v,
            Self::Uint(v) => v as i64,
            Self::Float(v) => v as i64,
        }
    }

    pub(super) fn as_u64(self) -> u64 {
        match self {
            Self::Int(v) => v as u64,
            Self::Uint(v) => v,
            Self::Float(v) => v as u64,
        }
    }
}

/// The arguments of a numeric builtin and the kind of its result.
pub fn numeric_args<const N: usize>(args: &[Element], func_name: &str) -> Result<([Num; N], NumKind), Signal> {
    let mut nums = [Num::Uint(0); N];
    for (i, num) in nums.iter_mut().enumerate() {
        *num = Num::from_element(arg(args, i, func_name)?, func_name)?;
    }
    let kind = Num::kind_of(&nums);
    Ok((nums, kind))
}

/// The float arguments `args[..N]` of a math builtin.
pub fn float_args<const N: usize>(args: &[Element], func_name: &str) -> Result<[f64; N], Signal> {
    let mut values = [0.0; N];
    for (i, value) in values.iter_mut().enumerate() {
        *value = extract_f64(arg(args, i, func_name)?, func_name)?;
    }
    Ok(values)
}

/// A float argument from 0 to 1.
pub fn unit_arg(args: &[Element], index: usize, name: &str, func_name: &str) -> Result<f64, Signal> {
    let v = extract_f64(arg(args, index, func_name)?, func_name)?;
    if !(0.0..=1.0).contains(&v) {
        return Err(Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Invalid {name} `{v}` in `APICA::{func_name}`: expected 0 to 1"),
        ));
    }
    Ok(v)
}
