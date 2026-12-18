//! `APICA::MoveResult`: the builtin structure `APICA::MoveRect` returns.

use crate::bytecodes::TypeBytecode;

/// Internal name of the structure, written `struct<APICA::MoveResult>` in source code.
pub const MOVE_RESULT_STRUCT_NAME: &str = "APICA::MoveResult";

/// The attributes, never null, in declaration order (the compiler designates them by
/// index): where the rectangle stops, then the sides an obstacle stopped.
pub const MOVE_RESULT_FIELDS: &[(&str, TypeBytecode)] = &[
    ("x", TypeBytecode::Float),
    ("y", TypeBytecode::Float),
    ("hit_left", TypeBytecode::Bool),
    ("hit_right", TypeBytecode::Bool),
    ("hit_top", TypeBytecode::Bool),
    ("hit_bottom", TypeBytecode::Bool),
];
