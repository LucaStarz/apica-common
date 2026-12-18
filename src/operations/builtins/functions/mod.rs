//! The builtin functions whose result only depends on their arguments (maths, colours, parsing):
//! the virtual machine runs them, and the compiler computes the calls whose arguments are known.

mod arguments;
mod maths;
mod parsing;

use crate::bytecodes::BuiltinFunctionBytecode;
use crate::constants::graphics::easing::ApicaEasing;
use crate::constants::errors;
use crate::results::{Element, OperationResult, Signal};
use crate::values::Value;

pub use arguments::{
    Num, NumKind, OPAQUE, Rgba, arg, argb_channels, extract_channel, extract_color, extract_f64,
    extract_str, extract_u64, float_args, numeric_args, unit_arg,
};
pub use maths::{
    argb_value, float_value, hsv_to_rgb, min_greater_than_max, min_max, mix_towards, uint_value,
    wrap,
};
pub use parsing::{parse_float, parse_int, parse_magnitude, parse_uint, split_radix};

/// Most decimals of `APICA::FormatFloat`.
pub const MAX_DECIMALS: u64 = 20;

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
        B::ParseColor | B::ColorToHex | B::JoinPath | B::GetFileName | B::GetFileExtension | B::GetParentPath | B::ParseJSON | B::ToJSON | B::ParseCSV | B::Compress | B::Decompress | B::EncodeBase64 | B::DecodeBase64 | B::HashText | B::FromCodePoint => crate::operations::builtins::data::call(bytecode, args),
        B::DistanceToLine | B::GetClosestPointOnLine | B::DistanceToRect | B::BounceVector | B::GetRectOverlap | B::DoPolygonsCollide | B::CheckCirclePolygonCollision | B::Raycast | B::RaycastTilemap | B::HasLineOfSight => crate::operations::builtins::geometry::call(bytecode, args),
        _ => Err(Signal::error(errors::ARGUMENT_ERROR, format!("`APICA::{bytecode:?}` is not a computation"))),
    }
}
