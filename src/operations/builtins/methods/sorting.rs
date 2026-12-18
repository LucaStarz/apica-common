//! Order of the values: `sort`, `min`, `max`…

use std::cmp::Ordering;
use crate::constants::errors;
use crate::operations::repr;
use crate::results::{Element, OperationResult, Signal};
use crate::values::Value;
use super::items;

/// Shuffles the list `target` in place (Fisher-Yates); `below(n)` is a uniform random
/// number in `[0, n)`.
pub fn shuffle(target: &mut Value, mut below: impl FnMut(u64) -> u64) -> OperationResult {
    match target {
        Value::List(list) => {
            let items = items(&mut list.items, "shuffle")?;
            for i in (1..items.len()).rev() {
                let j = below(i as u64 + 1) as usize;
                items.swap(i, j);
            }
            Ok(Element::init(Value::Null))
        }
        Value::Null => Err(Signal::null_method_error("shuffle")),
        _ => Err(Signal::error(errors::METHOD_ERROR, "Method `shuffle` is only available on list")),
    }
}

/// Sorts the list `target` in place by `keys`, the key of each of its elements in order.
/// Elements with equal keys keep their order.
pub fn sort_by_keys(target: &mut Value, keys: Vec<Value>) -> OperationResult {
    match target {
        Value::List(list) => {
            let items = items(&mut list.items, "sortBy")?;
            if items.len() != keys.len() {
                return Err(Signal::error(
                    errors::METHOD_ERROR,
                    "The function given to `sortBy` changed the length of the list",
                ));
            }
            for pair in keys.windows(2) {
                compare_values(&pair[0], &pair[1])?;
            }
            if let Some(first) = keys.first() {
                compare_values(first, first)?;
            }
            let mut keyed: Vec<(Value, Value)> = keys.into_iter().zip(std::mem::take(items)).collect();
            keyed.sort_by(|(a, _), (b, _)| compare_values(a, b).unwrap_or(Ordering::Equal));
            *items = keyed.into_iter().map(|(_, item)| item).collect();
            Ok(Element::init(Value::Null))
        }
        Value::Null => Err(Signal::null_method_error("sortBy")),
        _ => Err(Signal::error(errors::METHOD_ERROR, "Method `sortBy` is only available on list")),
    }
}

/// Order of two list elements for `sort`: numbers (`int`, `uint`, `float`) by value,
/// strings by their characters, then `char` and `bool` among themselves; `null` comes
/// first. A `TypeError` for values that do not compare (a string and a number…).
pub fn compare_values(a: &Value, b: &Value) -> Result<Ordering, Signal> {
    use Value as V;
    let number = |v: &Value| match v {
        V::Integer(Some(i)) => Some(*i as f64),
        V::UnsignedInteger(Some(u)) => Some(*u as f64),
        V::Float(Some(f)) => Some(*f),
        _ => None,
    };
    let ordering = match (a, b) {
        (a, b) if a.is_null() || b.is_null() => Some(b.is_null().cmp(&a.is_null())),
        (V::Integer(Some(x)), V::Integer(Some(y))) => Some(x.cmp(y)),
        (V::UnsignedInteger(Some(x)), V::UnsignedInteger(Some(y))) => Some(x.cmp(y)),
        (V::String(Some(x)), V::String(Some(y))) => Some(x.cmp(y)),
        (V::Character(Some(x)), V::Character(Some(y))) => Some(x.cmp(y)),
        (V::Boolean(Some(x)), V::Boolean(Some(y))) => Some(x.cmp(y)),
        _ => match (number(a), number(b)) {
            // NaN sorts last.
            (Some(x), Some(y)) => Some(x.total_cmp(&y)),
            _ => None,
        },
    };
    ordering.ok_or_else(|| {
        Signal::error(
            errors::TYPE_ERROR,
            format!("Cannot order {} and {}", repr(&Element::init(a.clone())), repr(&Element::init(b.clone()))),
        )
    })
}
