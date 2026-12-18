use crate::values::Value;

pub enum ShiftExtract {
    Ok(u64),
    Negative,
    Unsupported,
}

pub fn extract_shift_amount(right: &Value) -> ShiftExtract {
    match right {
        Value::Integer(Some(v)) => {
            if *v < 0 {
                ShiftExtract::Negative
            } else {
                ShiftExtract::Ok(*v as u64)
            }
        }
        Value::UnsignedInteger(Some(v)) => ShiftExtract::Ok(*v),
        Value::Boolean(Some(v)) => ShiftExtract::Ok(u64::from(*v)),
        Value::Character(Some(v)) => ShiftExtract::Ok(u64::from(*v)),
        _ => ShiftExtract::Unsupported,
    }
}

pub fn compare_ordered(left: &Value, right: &Value) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering;
    match (left, right) {
        (Value::Integer(Some(l)), Value::Integer(Some(r))) => Some(l.cmp(r)),
        (Value::Integer(Some(l)), Value::UnsignedInteger(Some(r))) => {
            if *l < 0 {
                Some(Ordering::Less)
            } else {
                Some((*l as u64).cmp(r))
            }
        }
        (Value::Integer(Some(l)), Value::Float(Some(r))) => (*l as f64).partial_cmp(r),
        (Value::Integer(Some(l)), Value::Boolean(Some(r))) => Some(l.cmp(&i64::from(*r))),
        (Value::Integer(Some(l)), Value::Character(Some(r))) => Some(l.cmp(&i64::from(*r))),

        (Value::UnsignedInteger(Some(l)), Value::Integer(Some(r))) => {
            if *r < 0 {
                Some(Ordering::Greater)
            } else {
                Some(l.cmp(&(*r as u64)))
            }
        }
        (Value::UnsignedInteger(Some(l)), Value::UnsignedInteger(Some(r))) => Some(l.cmp(r)),
        (Value::UnsignedInteger(Some(l)), Value::Float(Some(r))) => (*l as f64).partial_cmp(r),
        (Value::UnsignedInteger(Some(l)), Value::Boolean(Some(r))) => Some(l.cmp(&u64::from(*r))),
        (Value::UnsignedInteger(Some(l)), Value::Character(Some(r))) => Some(l.cmp(&u64::from(*r))),

        (Value::Float(Some(l)), Value::Integer(Some(r))) => l.partial_cmp(&(*r as f64)),
        (Value::Float(Some(l)), Value::UnsignedInteger(Some(r))) => l.partial_cmp(&(*r as f64)),
        (Value::Float(Some(l)), Value::Float(Some(r))) => l.partial_cmp(r),
        (Value::Float(Some(l)), Value::Boolean(Some(r))) => l.partial_cmp(&f64::from(u8::from(*r))),
        (Value::Float(Some(l)), Value::Character(Some(r))) => l.partial_cmp(&f64::from(*r)),

        (Value::Boolean(Some(l)), Value::Integer(Some(r))) => Some(i64::from(*l).cmp(r)),
        (Value::Boolean(Some(l)), Value::UnsignedInteger(Some(r))) => Some(u64::from(*l).cmp(r)),
        (Value::Boolean(Some(l)), Value::Float(Some(r))) => f64::from(u8::from(*l)).partial_cmp(r),
        (Value::Boolean(Some(l)), Value::Boolean(Some(r))) => Some(l.cmp(r)),
        (Value::Boolean(Some(l)), Value::Character(Some(r))) => Some(u32::from(*l).cmp(r)),

        (Value::Character(Some(l)), Value::Integer(Some(r))) => Some(i64::from(*l).cmp(r)),
        (Value::Character(Some(l)), Value::UnsignedInteger(Some(r))) => Some(u64::from(*l).cmp(r)),
        (Value::Character(Some(l)), Value::Float(Some(r))) => f64::from(*l).partial_cmp(r),
        (Value::Character(Some(l)), Value::Boolean(Some(r))) => Some(l.cmp(&u32::from(*r))),
        (Value::Character(Some(l)), Value::Character(Some(r))) => Some(l.cmp(r)),

        _ => None,
    }
}

pub fn equals_value(left: &Value, right: &Value) -> Option<bool> {
    match left {
        Value::Null => Some(right.is_null()),
        Value::Integer(l) => match right {
            Value::Null => Some(l.is_none()),
            Value::Integer(r) => Some(l == r),
            Value::UnsignedInteger(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => *lv >= 0 && (*lv as u64) == *rv,
                (None, None) => true,
                _ => false,
            }),
            Value::Float(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => (*lv as f64) == *rv,
                (None, None) => true,
                _ => false,
            }),
            Value::Boolean(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => *lv == i64::from(*rv),
                (None, None) => true,
                _ => false,
            }),
            Value::Character(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => *lv == i64::from(*rv),
                (None, None) => true,
                _ => false,
            }),
            _ => None,
        },
        Value::UnsignedInteger(l) => match right {
            Value::Null => Some(l.is_none()),
            Value::Integer(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => *rv >= 0 && *lv == (*rv as u64),
                (None, None) => true,
                _ => false,
            }),
            Value::UnsignedInteger(r) => Some(l == r),
            Value::Float(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => (*lv as f64) == *rv,
                (None, None) => true,
                _ => false,
            }),
            Value::Boolean(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => *lv == u64::from(*rv),
                (None, None) => true,
                _ => false,
            }),
            Value::Character(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => *lv == u64::from(*rv),
                (None, None) => true,
                _ => false,
            }),
            _ => None,
        },
        Value::Float(l) => match right {
            Value::Null => Some(l.is_none()),
            Value::Integer(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => *lv == (*rv as f64),
                (None, None) => true,
                _ => false,
            }),
            Value::UnsignedInteger(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => *lv == (*rv as f64),
                (None, None) => true,
                _ => false,
            }),
            Value::Float(r) => Some(l == r),
            Value::Boolean(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => *lv == f64::from(u8::from(*rv)),
                (None, None) => true,
                _ => false,
            }),
            Value::Character(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => *lv == f64::from(*rv),
                (None, None) => true,
                _ => false,
            }),
            _ => None,
        },
        Value::Boolean(l) => match right {
            Value::Null => Some(l.is_none()),
            Value::Integer(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => i64::from(*lv) == *rv,
                (None, None) => true,
                _ => false,
            }),
            Value::UnsignedInteger(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => u64::from(*lv) == *rv,
                (None, None) => true,
                _ => false,
            }),
            Value::Float(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => f64::from(u8::from(*lv)) == *rv,
                (None, None) => true,
                _ => false,
            }),
            Value::Boolean(r) => Some(l == r),
            Value::Character(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => u32::from(*lv) == *rv,
                (None, None) => true,
                _ => false,
            }),
            _ => None,
        },
        Value::Character(l) => match right {
            Value::Null => Some(l.is_none()),
            Value::Integer(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => i64::from(*lv) == *rv,
                (None, None) => true,
                _ => false,
            }),
            Value::UnsignedInteger(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => u64::from(*lv) == *rv,
                (None, None) => true,
                _ => false,
            }),
            Value::Float(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => f64::from(*lv) == *rv,
                (None, None) => true,
                _ => false,
            }),
            Value::Boolean(r) => Some(match (l, r) {
                (Some(lv), Some(rv)) => *lv == u32::from(*rv),
                (None, None) => true,
                _ => false,
            }),
            Value::Character(r) => Some(l == r),
            _ => None,
        },
        Value::String(l) => match right {
            Value::Null => Some(l.is_none()),
            Value::String(r) => Some(l == r),
            _ => None,
        },
        Value::Error(l) => match right {
            Value::Null => Some(l.name.is_none()),
            Value::Error(r) => Some(l.name == r.name),
            _ => None,
        },
        Value::Type(l) => match right {
            Value::Null => Some(false),
            Value::Type(r) => Some(l.equals(r)),
            _ => None,
        },
        Value::Reference(l) => match right {
            Value::Null => Some(l.index.is_none()),
            Value::Reference(r) => Some(l.index == r.index && l.path == r.path),
            _ => None,
        },
        // Two instances are equal when they are of the same structure and their fields
        // are equal one by one.
        Value::Struct(l) => match right {
            Value::Null => Some(l.fields.is_none()),
            Value::Struct(r) => {
                if l.name != r.name {
                    return Some(false);
                }
                match (&l.fields, &r.fields) {
                    (None, None) => Some(true),
                    (Some(lf), Some(rf)) => Some(
                        lf.len() == rf.len()
                            && lf
                                .iter()
                                .zip(rf.iter())
                                .all(|((_, a), (_, b))| equals_value(a, b) == Some(true)),
                    ),
                    _ => Some(false),
                }
            }
            _ => None,
        },
        Value::Function(l) => match right {
            Value::Null => Some(l.address.is_none()),
            Value::Function(r) => Some(l.address == r.address),
            _ => None,
        },
        Value::List(l) => match right {
            Value::Null => Some(l.items.is_none()),
            Value::List(r) => {
                if !l.r#type.equals(&r.r#type) {
                    return Some(false);
                }
                match (&l.items, &r.items) {
                    (None, None) => Some(true),
                    (Some(li), Some(ri)) => {
                        if li.len() != ri.len() {
                            return Some(false);
                        }
                        for (a, b) in li.iter().zip(ri.iter()) {
                            if equals_value(a, b) != Some(true) {
                                return Some(false);
                            }
                        }
                        Some(true)
                    }
                    _ => Some(false),
                }
            }
            _ => None,
        },
        Value::Set(l) => match right {
            Value::Null => Some(l.items.is_none()),
            Value::Set(r) => Some(match (&l.items, &r.items) {
                (None, None) => true,
                (Some(le), Some(re)) => le == re && (le.is_empty() || l.r#type.equals(&r.r#type)),
                _ => false,
            }),
            _ => None,
        },
        Value::Dict(l) => match right {
            Value::Null => Some(l.entries.is_none()),
            Value::Dict(r) => {
                let both_empty = l.entries.as_ref().is_some_and(|e| e.is_empty())
                    && r.entries.as_ref().is_some_and(|e| e.is_empty());
                if !both_empty
                    && (!l.key_type.equals(&r.key_type) || !l.value_type.equals(&r.value_type))
                {
                    return Some(false);
                }
                match (&l.entries, &r.entries) {
                    (None, None) => Some(true),
                    (Some(le), Some(re)) => {
                        if le.len() != re.len() {
                            return Some(false);
                        }
                        for (k, lv) in le {
                            let Some(rv) = re.get(k) else {
                                return Some(false);
                            };
                            if equals_value(lv, rv) != Some(true) {
                                return Some(false);
                            }
                        }
                        Some(true)
                    }
                    _ => Some(false),
                }
            }
            _ => None,
        },
    }
}