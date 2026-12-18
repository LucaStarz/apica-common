//! The builtin structures added in 0.14.0: `APICA::Size`, `APICA::Point`, `APICA::Rect` and
//! `APICA::RayHit`. Their attributes are never null and are designated by index.

use crate::bytecodes::TypeBytecode;

/// A width and a height (`APICA::MeasureText`).
pub const SIZE_STRUCT_NAME: &str = "APICA::Size";
pub const SIZE_FIELDS: &[(&str, TypeBytecode)] = &[
    ("width", TypeBytecode::Float),
    ("height", TypeBytecode::Float),
];

/// A point or a vector.
pub const POINT_STRUCT_NAME: &str = "APICA::Point";
pub const POINT_FIELDS: &[(&str, TypeBytecode)] = &[
    ("x", TypeBytecode::Float),
    ("y", TypeBytecode::Float),
];

/// A rectangle: its top-left corner and its size.
pub const RECT_STRUCT_NAME: &str = "APICA::Rect";
pub const RECT_FIELDS: &[(&str, TypeBytecode)] = &[
    ("x", TypeBytecode::Float),
    ("y", TypeBytecode::Float),
    ("width", TypeBytecode::Float),
    ("height", TypeBytecode::Float),
];

/// Where a ray stops (`APICA::Raycast`): the point, the normal of the side it hits, the distance from the start and the index of the obstacle (the tile for a map).
pub const RAY_HIT_STRUCT_NAME: &str = "APICA::RayHit";
pub const RAY_HIT_FIELDS: &[(&str, TypeBytecode)] = &[
    ("x", TypeBytecode::Float),
    ("y", TypeBytecode::Float),
    ("normal_x", TypeBytecode::Float),
    ("normal_y", TypeBytecode::Float),
    ("distance", TypeBytecode::Float),
    ("index", TypeBytecode::UnsignedInt),
];

/// Every structure of this module, with its attributes.
pub const BUILTIN_SHAPES: &[(&str, &[(&str, TypeBytecode)])] = &[
    (SIZE_STRUCT_NAME, SIZE_FIELDS),
    (POINT_STRUCT_NAME, POINT_FIELDS),
    (RECT_STRUCT_NAME, RECT_FIELDS),
    (RAY_HIT_STRUCT_NAME, RAY_HIT_FIELDS),
];
