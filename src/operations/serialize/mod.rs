//! `value.serialize()` and `text.deserialize()`: values to text and back.
//!
//! The text keeps the exact type of every value, so a deserialized value is the
//! serialized one:
//!
//! ```text
//! null              a null value; null<int>, null<list<int!>> for a typed null
//! -12   12u   1.5   an int, a uint (`u`), a float (`.`, an exponent, inf, -inf, NaN)
//! true  'a'  "text" a bool, a char, a string ("\n", "\t", "\\", "\"", "\u{1F600}")
//! list<int!>[1, 2]
//! dict<string!, uint!>{"a": 1u, "b": 2u}
//! set<int!>{1, 2}
//! struct<Player>{name: "Ada", lives: 3u}
//! ```
//!
//! Functions, references, types and errors cannot be serialized (only their null
//! values can).

mod reader;
mod writer;

use crate::constants::errors;
use crate::results::Signal;

pub use reader::deserialize;
pub use writer::serialize;

/// Deepest nesting of lists, dictionaries and structures `deserialize` reads.
pub const MAX_DEPTH: usize = 256;

fn error(details: impl Into<String>) -> Signal {
    Signal::error(errors::SERIALIZATION_ERROR, details)
}

#[cfg(test)]
mod tests;
