//! Computations on numbers and colours.

use crate::constants::errors;
use crate::results::{Element, OperationResult, Signal};
use crate::values::Value;
use super::arguments::{NumKind, Rgba, arg, extract_color, numeric_args, unit_arg};

pub fn float_value(v: f64) -> OperationResult {
    Ok(Element::init(Value::Float(Some(v))))
}

pub fn uint_value(v: u64) -> OperationResult {
    Ok(Element::init(Value::UnsignedInteger(Some(v))))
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

/// A `0xAARRGGBB` colour mixed towards `target` (0 or 255 on each channel) by `amount`,
/// its alpha kept.
pub fn mix_towards(args: &[Element], target: f64, func_name: &str) -> OperationResult {
    let (r, g, b, a) = extract_color(arg(args, 0, func_name)?, func_name)?;
    let amount = unit_arg(args, 1, "amount", func_name)?;
    let mix = |c: u8| (f64::from(c) + (target - f64::from(c)) * amount).round() as u8;
    argb_value((mix(r), mix(g), mix(b), a))
}
