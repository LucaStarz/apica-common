//! The builtin functions whose result only depends on their arguments (maths, colours, parsing):
//! the virtual machine runs them, and the compiler computes the calls whose arguments are known.

use crate::bytecodes::BuiltinFunctionBytecode;
use crate::constants::easing::ApicaEasing;
use crate::constants::errors;
use crate::results::{Element, OperationResult, Signal};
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

    fn as_f64(self) -> f64 {
        match self {
            Self::Int(v) => v as f64,
            Self::Uint(v) => v as f64,
            Self::Float(v) => v,
        }
    }

    /// Wraps like the arithmetic operators for a `uint` above `i64::MAX`.
    fn as_i64(self) -> i64 {
        match self {
            Self::Int(v) => v,
            Self::Uint(v) => v as i64,
            Self::Float(v) => v as i64,
        }
    }

    fn as_u64(self) -> u64 {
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

pub fn float_value(v: f64) -> OperationResult {
    Ok(Element::init(Value::Float(Some(v))))
}

pub fn uint_value(v: u64) -> OperationResult {
    Ok(Element::init(Value::UnsignedInteger(Some(v))))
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

/// `0xAARRGGBB` value of a colour.
pub fn argb_value((r, g, b, a): Rgba) -> OperationResult {
    uint_value(u64::from(a) << 24 | u64::from(r) << 16 | u64::from(g) << 8 | u64::from(b))
}

/// Opaque colour of `hue` (degrees, any value), `saturation` and `value` (0 to 1).
pub fn hsv_to_rgb(hue: f64, saturation: f64, value: f64) -> Rgba {
    let h = hue.rem_euclid(360.0) / 60.0;
    let chroma = value * saturation;
    let x = chroma * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u8 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let m = value - chroma;
    let channel = |c: f64| ((c + m) * 255.0).round() as u8;
    (channel(r), channel(g), channel(b), 255)
}

/// `APICA::Wrap(value, min, max)`: `value` brought into `[min, max)`.
pub fn wrap(args: &[Element]) -> OperationResult {
    let ([value, min, max], kind) = numeric_args(args, "Wrap")?;
    let empty_range = |lo: &dyn std::fmt::Display, hi: &dyn std::fmt::Display| {
        Signal::error(
            errors::ARGUMENT_ERROR,
            format!("Invalid range in `APICA::Wrap`: min `{lo}` must be less than max `{hi}`"),
        )
    };
    let value = match kind {
        NumKind::Float => {
            let (v, lo, hi) = (value.as_f64(), min.as_f64(), max.as_f64());
            if lo.is_nan() || hi.is_nan() || lo >= hi || !(hi - lo).is_finite() {
                return Err(empty_range(&lo, &hi));
            }
            // `rem_euclid` can round up to the span itself.
            let wrapped = lo + (v - lo).rem_euclid(hi - lo);
            Value::Float(Some(if wrapped >= hi { lo } else { wrapped }))
        }
        NumKind::Int => {
            let (v, lo, hi) = (i128::from(value.as_i64()), i128::from(min.as_i64()), i128::from(max.as_i64()));
            if lo >= hi {
                return Err(empty_range(&lo, &hi));
            }
            Value::Integer(Some((lo + (v - lo).rem_euclid(hi - lo)) as i64))
        }
        NumKind::Uint => {
            let (v, lo, hi) = (i128::from(value.as_u64()), i128::from(min.as_u64()), i128::from(max.as_u64()));
            if lo >= hi {
                return Err(empty_range(&lo, &hi));
            }
            Value::UnsignedInteger(Some((lo + (v - lo).rem_euclid(hi - lo)) as u64))
        }
    };
    Ok(Element::init(value))
}

pub fn min_greater_than_max(min: impl std::fmt::Display, max: impl std::fmt::Display, func_name: &str) -> Signal {
    Signal::error(
        errors::ARGUMENT_ERROR,
        format!("Invalid range in `APICA::{func_name}`: min `{min}` is greater than max `{max}`"),
    )
}

/// `APICA::Min` (`want_max` false) or `APICA::Max`.
pub fn min_max(args: &[Element], want_max: bool, func_name: &str) -> OperationResult {
    let ([a, b], kind) = numeric_args(args, func_name)?;
    let value = match kind {
        NumKind::Float => {
            let (a, b) = (a.as_f64(), b.as_f64());
            Value::Float(Some(if want_max { a.max(b) } else { a.min(b) }))
        }
        NumKind::Int => {
            let (a, b) = (a.as_i64(), b.as_i64());
            Value::Integer(Some(if want_max { a.max(b) } else { a.min(b) }))
        }
        NumKind::Uint => {
            let (a, b) = (a.as_u64(), b.as_u64());
            Value::UnsignedInteger(Some(if want_max { a.max(b) } else { a.min(b) }))
        }
    };
    Ok(Element::init(value))
}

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

/// Most decimals of `APICA::FormatFloat`.
pub const MAX_DECIMALS: u64 = 20;

/// A `0xAARRGGBB` colour mixed towards `target` (0 or 255 on each channel) by `amount`,
/// its alpha kept.
pub fn mix_towards(args: &[Element], target: f64, func_name: &str) -> OperationResult {
    let (r, g, b, a) = extract_color(arg(args, 0, func_name)?, func_name)?;
    let amount = unit_arg(args, 1, "amount", func_name)?;
    let mix = |c: u8| (f64::from(c) + (target - f64::from(c)) * amount).round() as u8;
    argb_value((mix(r), mix(g), mix(b), a))
}

/// Runs `APICA::{bytecode}`; `None` when it needs more than its arguments (a window, a
/// random generator…).
pub fn call_function(bytecode: BuiltinFunctionBytecode, args: &[Element]) -> Option<OperationResult> {
    is_pure(bytecode).then(|| eval(bytecode, args))
}

/// Whether the result of the function only depends on its arguments.
pub const fn is_pure(bytecode: BuiltinFunctionBytecode) -> bool {
    use BuiltinFunctionBytecode as B;
    matches!(
        bytecode,
        B::Abs
            | B::Sign
            | B::Min
            | B::Max
            | B::Clamp
            | B::Sqrt
            | B::Pow
            | B::Floor
            | B::Ceil
            | B::Round
            | B::Lerp
            | B::Sin
            | B::Cos
            | B::Tan
            | B::Atan2
            | B::ToRadians
            | B::ToDegrees
            | B::Distance
            | B::Angle
            | B::ParseInt
            | B::ParseUint
            | B::ParseFloat
            | B::RGBColor
            | B::RGBAColor
            | B::HSVColor
            | B::LerpColor
            | B::ColorWithAlpha
            | B::EaseIn
            | B::EaseOut
            | B::EaseInOut
            | B::Wrap
            | B::MoveTowards
            | B::Asin
            | B::Acos
            | B::Log
            | B::Exp
            | B::HexColor
            | B::GetColorRed
            | B::GetColorGreen
            | B::GetColorBlue
            | B::GetColorAlpha
            | B::LightenColor
            | B::DarkenColor
            | B::InvertColor
            | B::SmoothStep
            | B::Fract
            | B::Hypot
            | B::Remap
            | B::FormatFloat
            | B::ParseColor
            | B::ColorToHex
            | B::JoinPath
            | B::GetFileName
            | B::GetFileExtension
            | B::GetParentPath
            | B::ParseJSON
            | B::ToJSON
            | B::ParseCSV
            | B::Compress
            | B::Decompress
            | B::EncodeBase64
            | B::DecodeBase64
            | B::HashText
            | B::FromCodePoint
            | B::DistanceToLine
            | B::GetClosestPointOnLine
            | B::DistanceToRect
            | B::BounceVector
            | B::GetRectOverlap
            | B::DoPolygonsCollide
            | B::CheckCirclePolygonCollision
            | B::Raycast
            | B::RaycastTilemap
            | B::HasLineOfSight
    )
}

fn eval(bytecode: BuiltinFunctionBytecode, args: &[Element]) -> OperationResult {
    use BuiltinFunctionBytecode as B;
    match bytecode {
        B::Abs => {
            let ([x], _) = numeric_args(args, "Abs")?;
            Ok(Element::init(match x {
                Num::Int(v) => Value::Integer(Some(v.wrapping_abs())),
                Num::Uint(v) => Value::UnsignedInteger(Some(v)),
                Num::Float(v) => Value::Float(Some(v.abs())),
            }))
        }
        B::Sign => {
            let ([x], _) = numeric_args(args, "Sign")?;
            Ok(Element::init(match x {
                Num::Int(v) => Value::Integer(Some(v.signum())),
                Num::Uint(v) => Value::UnsignedInteger(Some(v.min(1))),
                Num::Float(v) => Value::Float(Some(if v == 0.0 || v.is_nan() { v } else { v.signum() })),
            }))
        }
        B::Min => min_max(args, false, "Min"),
        B::Max => min_max(args, true, "Max"),
        B::Clamp => {
            let ([value, min, max], kind) = numeric_args(args, "Clamp")?;
            let value = match kind {
                NumKind::Float => {
                    let (v, lo, hi) = (value.as_f64(), min.as_f64(), max.as_f64());
                    if lo.is_nan() || hi.is_nan() || lo > hi {
                        return Err(min_greater_than_max(lo, hi, "Clamp"));
                    }
                    Value::Float(Some(v.max(lo).min(hi)))
                }
                NumKind::Int => {
                    let (v, lo, hi) = (value.as_i64(), min.as_i64(), max.as_i64());
                    if lo > hi {
                        return Err(min_greater_than_max(lo, hi, "Clamp"));
                    }
                    Value::Integer(Some(v.clamp(lo, hi)))
                }
                NumKind::Uint => {
                    let (v, lo, hi) = (value.as_u64(), min.as_u64(), max.as_u64());
                    if lo > hi {
                        return Err(min_greater_than_max(lo, hi, "Clamp"));
                    }
                    Value::UnsignedInteger(Some(v.clamp(lo, hi)))
                }
            };
            Ok(Element::init(value))
        }
        B::Sqrt => {
            let [x] = float_args(args, "Sqrt")?;
            if x < 0.0 {
                return Err(Signal::error(
                    errors::NEGATIVE_OPERAND_ERROR,
                    format!("Square root of the negative number `{x}` in `APICA::Sqrt`"),
                ));
            }
            float_value(x.sqrt())
        }
        B::Pow => {
            let [base, exponent] = float_args(args, "Pow")?;
            float_value(base.powf(exponent))
        }
        B::Floor => float_value(float_args::<1>(args, "Floor")?[0].floor()),
        B::Ceil => float_value(float_args::<1>(args, "Ceil")?[0].ceil()),
        B::Round => float_value(float_args::<1>(args, "Round")?[0].round()),
        B::Lerp => {
            let [a, b, t] = float_args(args, "Lerp")?;
            float_value(a + (b - a) * t)
        }
        B::Sin => float_value(float_args::<1>(args, "Sin")?[0].sin()),
        B::Cos => float_value(float_args::<1>(args, "Cos")?[0].cos()),
        B::Tan => float_value(float_args::<1>(args, "Tan")?[0].tan()),
        B::Atan2 => {
            let [y, x] = float_args(args, "Atan2")?;
            float_value(y.atan2(x))
        }
        B::ToRadians => float_value(float_args::<1>(args, "ToRadians")?[0].to_radians()),
        B::ToDegrees => float_value(float_args::<1>(args, "ToDegrees")?[0].to_degrees()),
        B::Distance => {
            let [x1, y1, x2, y2] = float_args(args, "Distance")?;
            float_value((x2 - x1).hypot(y2 - y1))
        }
        B::Angle => {
            let [x1, y1, x2, y2] = float_args(args, "Angle")?;
            float_value((y2 - y1).atan2(x2 - x1))
        }
        B::ParseInt => {
            let text = extract_str(arg(args, 0, "ParseInt")?, "ParseInt")?;
            Ok(Element::init(Value::Integer(parse_int(text))))
        }
        B::ParseUint => {
            let text = extract_str(arg(args, 0, "ParseUint")?, "ParseUint")?;
            Ok(Element::init(Value::UnsignedInteger(parse_uint(text))))
        }
        B::ParseFloat => {
            let text = extract_str(arg(args, 0, "ParseFloat")?, "ParseFloat")?;
            Ok(Element::init(Value::Float(parse_float(text))))
        }
        B::RGBColor => {
            let r = extract_channel(args, 0, "red", "RGBColor")?;
            let g = extract_channel(args, 1, "green", "RGBColor")?;
            let b = extract_channel(args, 2, "blue", "RGBColor")?;
            uint_value(OPAQUE | r << 16 | g << 8 | b)
        }
        B::RGBAColor => {
            let r = extract_channel(args, 0, "red", "RGBAColor")?;
            let g = extract_channel(args, 1, "green", "RGBAColor")?;
            let b = extract_channel(args, 2, "blue", "RGBAColor")?;
            let a = extract_channel(args, 3, "alpha", "RGBAColor")?;
            uint_value(a << 24 | r << 16 | g << 8 | b)
        }
        B::HSVColor => {
            let hue = extract_f64(arg(args, 0, "HSVColor")?, "HSVColor")?;
            if !hue.is_finite() {
                return Err(Signal::error(
                    errors::ARGUMENT_ERROR,
                    format!("Invalid hue `{hue}` in `APICA::HSVColor`: expected a finite number of degrees"),
                ));
            }
            let saturation = unit_arg(args, 1, "saturation", "HSVColor")?;
            let value = unit_arg(args, 2, "value", "HSVColor")?;
            argb_value(hsv_to_rgb(hue, saturation, value))
        }
        B::LerpColor => {
            let from = extract_color(arg(args, 0, "LerpColor")?, "LerpColor")?;
            let to = extract_color(arg(args, 1, "LerpColor")?, "LerpColor")?;
            let t = extract_f64(arg(args, 2, "LerpColor")?, "LerpColor")?;
            let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
            let mix = |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * t).round() as u8;
            argb_value((mix(from.0, to.0), mix(from.1, to.1), mix(from.2, to.2), mix(from.3, to.3)))
        }
        B::ColorWithAlpha => {
            let (r, g, b, _) = extract_color(arg(args, 0, "ColorWithAlpha")?, "ColorWithAlpha")?;
            let alpha = extract_channel(args, 1, "alpha", "ColorWithAlpha")?;
            argb_value((r, g, b, alpha as u8))
        }
        B::EaseIn | B::EaseOut | B::EaseInOut => {
            let (name, easing) = match bytecode {
                B::EaseIn => ("EaseIn", ApicaEasing::EaseIn),
                B::EaseOut => ("EaseOut", ApicaEasing::EaseOut),
                _ => ("EaseInOut", ApicaEasing::EaseInOut),
            };
            let [t] = float_args(args, name)?;
            float_value(easing.apply(t))
        }
        B::Wrap => wrap(args),
        B::MoveTowards => {
            let [current, target, step] = float_args(args, "MoveTowards")?;
            if step.is_nan() || step < 0.0 {
                return Err(Signal::error(
                    errors::ARGUMENT_ERROR,
                    format!("Invalid max_step `{step}` in `APICA::MoveTowards`: expected a positive number"),
                ));
            }
            let distance = target - current;
            float_value(if distance.abs() <= step { target } else { current + step.copysign(distance) })
        }
        B::Asin | B::Acos => {
            let name = if bytecode == B::Asin { "Asin" } else { "Acos" };
            let [x] = float_args(args, name)?;
            if !(-1.0..=1.0).contains(&x) {
                return Err(Signal::error(
                    errors::ARGUMENT_ERROR,
                    format!("Invalid value `{x}` in `APICA::{name}`: expected -1 to 1"),
                ));
            }
            float_value(if bytecode == B::Asin { x.asin() } else { x.acos() })
        }
        B::Log => {
            let [x] = float_args(args, "Log")?;
            if x.is_nan() || x <= 0.0 {
                return Err(Signal::error(
                    errors::ARGUMENT_ERROR,
                    format!("Invalid value `{x}` in `APICA::Log`: expected a number above 0"),
                ));
            }
            float_value(x.ln())
        }
        B::Exp => float_value(float_args::<1>(args, "Exp")?[0].exp()),
        B::HexColor => {
            let (r, g, b, a) = extract_color(arg(args, 0, "HexColor")?, "HexColor")?;
            argb_value((r, g, b, a))
        }
        B::GetColorRed | B::GetColorGreen | B::GetColorBlue | B::GetColorAlpha => {
            let name = match bytecode {
                B::GetColorRed => "GetColorRed",
                B::GetColorGreen => "GetColorGreen",
                B::GetColorBlue => "GetColorBlue",
                _ => "GetColorAlpha",
            };
            let (r, g, b, a) = extract_color(arg(args, 0, name)?, name)?;
            uint_value(u64::from(match bytecode {
                B::GetColorRed => r,
                B::GetColorGreen => g,
                B::GetColorBlue => b,
                _ => a,
            }))
        }
        B::LightenColor => mix_towards(args, 255.0, "LightenColor"),
        B::DarkenColor => mix_towards(args, 0.0, "DarkenColor"),
        B::InvertColor => {
            let (r, g, b, a) = extract_color(arg(args, 0, "InvertColor")?, "InvertColor")?;
            argb_value((255 - r, 255 - g, 255 - b, a))
        }
        B::SmoothStep => {
            let [edge0, edge1, x] = float_args(args, "SmoothStep")?;
            if edge0 == edge1 {
                return float_value(if x < edge0 { 0.0 } else { 1.0 });
            }
            let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
            float_value(t * t * (3.0 - 2.0 * t))
        }
        B::Fract => {
            let [x] = float_args(args, "Fract")?;
            float_value(x - x.floor())
        }
        B::Hypot => {
            let [x, y] = float_args(args, "Hypot")?;
            float_value(x.hypot(y))
        }
        B::Remap => {
            let [value, from_min, from_max, to_min, to_max] = float_args(args, "Remap")?;
            if from_min == from_max {
                return Err(Signal::error(
                    errors::ARGUMENT_ERROR,
                    format!("Invalid range in `APICA::Remap`: from_min and from_max are both `{from_min}`"),
                ));
            }
            float_value(to_min + (value - from_min) * (to_max - to_min) / (from_max - from_min))
        }
        B::FormatFloat => {
            let [x] = float_args(args, "FormatFloat")?;
            let decimals = extract_u64(arg(args, 1, "FormatFloat")?, "FormatFloat")?;
            if decimals > MAX_DECIMALS {
                return Err(Signal::error(
                    errors::ARGUMENT_ERROR,
                    format!("Invalid decimals `{decimals}` in `APICA::FormatFloat`: expected at most {MAX_DECIMALS}"),
                ));
            }
            Ok(Element::init(Value::string(format!("{x:.*}", decimals as usize))))
        }
        B::ParseColor | B::ColorToHex | B::JoinPath | B::GetFileName | B::GetFileExtension | B::GetParentPath | B::ParseJSON | B::ToJSON | B::ParseCSV | B::Compress | B::Decompress | B::EncodeBase64 | B::DecodeBase64 | B::HashText | B::FromCodePoint => crate::operations::data::call(bytecode, args),
        B::DistanceToLine | B::GetClosestPointOnLine | B::DistanceToRect | B::BounceVector | B::GetRectOverlap | B::DoPolygonsCollide | B::CheckCirclePolygonCollision | B::Raycast | B::RaycastTilemap | B::HasLineOfSight => crate::operations::geometry::call(bytecode, args),
        _ => Err(Signal::error(errors::ARGUMENT_ERROR, format!("`APICA::{bytecode:?}` is not a computation"))),
    }
}
