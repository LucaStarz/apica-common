//! `APICA::ParticleConfig`: the builtin structure that describes the particles of
//! `APICA::EmitParticles`.

use crate::bytecodes::TypeBytecode;
use crate::values::{HandleType, Value};

/// Internal name of the structure, written `struct<APICA::ParticleConfig>` in source code.
pub const PARTICLE_CONFIG_STRUCT_NAME: &str = "APICA::ParticleConfig";

/// An attribute of the structure, never null.
pub struct ParticleField {
    pub name: &'static str,
    pub kind: TypeBytecode,
    /// `builtin<color>` for a colour.
    pub handle: Option<HandleType>,
    /// Value in the instance that `APICA::ParticleConfig()` returns.
    pub default: f64,
}

const fn float(name: &'static str, default: f64) -> ParticleField {
    ParticleField { name, kind: TypeBytecode::Float, handle: None, default }
}

const fn color(name: &'static str, default: u32) -> ParticleField {
    let default = default as f64;
    ParticleField { name, kind: TypeBytecode::UnsignedInt, handle: Some(HandleType::Color), default }
}

/// The attributes in declaration order (the compiler designates them by index).
pub const PARTICLE_CONFIG_FIELDS: &[ParticleField] = &[
    ParticleField { name: "count", kind: TypeBytecode::UnsignedInt, handle: None, default: 20.0 },
    // Seconds before a particle disappears.
    float("life_min", 0.4),
    float("life_max", 0.8),
    // Pixels per second.
    float("speed_min", 40.0),
    float("speed_max", 120.0),
    // Radians: the middle direction (0 is to the right), then the width of the cone around it.
    float("angle", 0.0),
    float("spread", std::f64::consts::TAU),
    // Pixels per second, each second; towards the bottom when positive.
    float("gravity", 0.0),
    // Width of a particle when it appears and when it disappears.
    float("size_start", 4.0),
    float("size_end", 0.0),
    color("color_start", 0xFFFF_FFFF),
    color("color_end", 0x00FF_FFFF),
    // Since 0.14.0: a frame of a spritesheet drawn in place of a square (`0`, the default, for none),
    // turned by `spin` radians per second, between the two.
    ParticleField { name: "spritesheet", kind: TypeBytecode::UnsignedInt, handle: Some(HandleType::Spritesheet), default: 0.0 },
    ParticleField { name: "frame", kind: TypeBytecode::UnsignedInt, handle: None, default: 0.0 },
    float("spin_min", 0.0),
    float("spin_max", 0.0),
];

impl ParticleField {
    pub fn default_value(&self) -> Value {
        match self.kind {
            TypeBytecode::UnsignedInt => Value::UnsignedInteger(Some(self.default as u64)),
            _ => Value::Float(Some(self.default)),
        }
    }
}
