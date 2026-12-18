use crate::bytecodes::{BuiltinMethodBytecode as M, TypeBytecode};
use crate::constants::errors;
use crate::operations::repr;
use crate::results::{Element, OperationResult};
use crate::values::{ListValue, TypeValue, Value};
use crate::values::dict_value::{DictKey, DictValue};
use super::{call_on_place, shuffle, sort_by_keys};

fn el(value: Value) -> Element {
    Element::init(value)
}

fn list(items: Vec<Value>, ty: TypeValue) -> Value {
    Value::List(Box::new(ListValue { items: Some(items), r#type: ty }))
}

fn error_name(result: OperationResult) -> String {
    match result {
        Err(signal) => match signal.value {
            Value::Error(e) => e.name.unwrap_or_default().to_string(),
            other => panic!("expected an error, got {other:?}"),
        },
        Ok(e) => panic!("expected an error, got {:?}", e.value),
    }
}

#[test]
fn lists() {
    let float = TypeValue::new(TypeBytecode::Float, false);
    let mut l = list(vec![Value::Float(Some(1.0))], float);
    call_on_place(&mut l, M::Push, &[el(Value::Integer(Some(2)))]).unwrap();
    call_on_place(&mut l, M::Insert, &[el(Value::Integer(Some(0))), el(Value::Float(Some(0.5)))]).unwrap();
    call_on_place(&mut l, M::Insert, &[el(Value::UnsignedInteger(Some(3))), el(Value::Float(Some(3.0)))]).unwrap();
    assert_eq!(repr(&el(l.clone())), "[0.5, 1.0, 2.0, 3.0]");
    // A negative index counts from the end: -1 inserts before the last element.
    call_on_place(&mut l, M::Insert, &[el(Value::Integer(Some(-1))), el(Value::Float(Some(2.5)))]).unwrap();
    assert_eq!(repr(&el(l.clone())), "[0.5, 1.0, 2.0, 2.5, 3.0]");
    assert_eq!(call_on_place(&mut l, M::RemoveAt, &[el(Value::Integer(Some(-2)))]).unwrap().value, Value::Float(Some(2.5)));
    assert_eq!(call_on_place(&mut l, M::Pop, &[]).unwrap().value, Value::Float(Some(3.0)));
    assert_eq!(call_on_place(&mut l, M::RemoveAt, &[el(Value::Integer(Some(-1)))]).unwrap().value, Value::Float(Some(2.0)));
    assert_eq!(call_on_place(&mut l, M::RemoveAt, &[el(Value::Integer(Some(0)))]).unwrap().value, Value::Float(Some(0.5)));
    assert_eq!(repr(&el(l.clone())), "[1.0]");

    assert_eq!(error_name(call_on_place(&mut l, M::Push, &[el(Value::Null)])), errors::NULLABILITY_ERROR);
    assert_eq!(error_name(call_on_place(&mut l, M::Push, &[el(Value::string("x"))])), errors::TYPE_ERROR);
    assert_eq!(error_name(call_on_place(&mut l, M::RemoveAt, &[el(Value::Integer(Some(1)))])), errors::INDEX_OUT_OF_BOUNDS_ERROR);
    assert_eq!(error_name(call_on_place(&mut l, M::Insert, &[el(Value::Integer(Some(2))), el(Value::Float(Some(1.0)))])), errors::INDEX_OUT_OF_BOUNDS_ERROR);
    call_on_place(&mut l, M::Clear, &[]).unwrap();
    assert_eq!(error_name(call_on_place(&mut l, M::Pop, &[])), errors::INDEX_OUT_OF_BOUNDS_ERROR);
    assert_eq!(error_name(call_on_place(&mut l, M::Remove, &[el(Value::Integer(Some(0)))])), errors::METHOD_ERROR);

    // A nullable element type takes `null`.
    let mut nullable = list(Vec::new(), TypeValue::new(TypeBytecode::String, true));
    call_on_place(&mut nullable, M::Push, &[el(Value::Null)]).unwrap();
    assert_eq!(repr(&el(nullable)), "[null]");

    let mut null_list = Value::List(Box::new(ListValue { items: None, r#type: TypeValue::new(TypeBytecode::Int, false) }));
    assert_eq!(error_name(call_on_place(&mut null_list, M::Push, &[el(Value::Integer(Some(1)))])), errors::NULL_METHOD_ERROR);
}

#[test]
fn reverse_sort_and_shuffle() {
    let int = TypeValue::new(TypeBytecode::Int, false);
    let ints = |v: &[i64]| list(v.iter().map(|i| Value::Integer(Some(*i))).collect(), int.clone());
    let mut l = ints(&[3, -1, 2]);
    call_on_place(&mut l, M::Sort, &[]).unwrap();
    assert_eq!(repr(&el(l.clone())), "[-1, 2, 3]");
    call_on_place(&mut l, M::Reverse, &[]).unwrap();
    assert_eq!(repr(&el(l.clone())), "[3, 2, -1]");

    let mut words = list(
        vec![Value::string("pear"), Value::String(None), Value::string("apple")],
        TypeValue::new(TypeBytecode::String, true),
    );
    call_on_place(&mut words, M::Sort, &[]).unwrap();
    assert_eq!(repr(&el(words)), "[null, apple, pear]");

    let mut floats = list(
        vec![Value::Float(Some(f64::NAN)), Value::Float(Some(0.5)), Value::Float(Some(-2.0))],
        TypeValue::new(TypeBytecode::Float, false),
    );
    call_on_place(&mut floats, M::Sort, &[]).unwrap();
    assert_eq!(repr(&el(floats)), "[-2.0, 0.5, NaN]");

    let mut mixed = list(vec![Value::Integer(Some(1)), Value::string("a")], TypeValue::new(TypeBytecode::Any, true));
    assert_eq!(error_name(call_on_place(&mut mixed, M::Sort, &[])), errors::TYPE_ERROR);
    let mut lists = list(vec![list(vec![], int.clone())], TypeValue::new(TypeBytecode::List, false));
    assert_eq!(error_name(call_on_place(&mut lists, M::Sort, &[])), errors::TYPE_ERROR, "a single element is checked too");
    assert_eq!(error_name(call_on_place(&mut Value::string("ab"), M::Reverse, &[])), errors::METHOD_ERROR);

    // A `below` always picking the first remaining index rotates the list.
    let mut l = ints(&[1, 2, 3, 4]);
    shuffle(&mut l, |_| 0).unwrap();
    assert_eq!(repr(&el(l.clone())), "[2, 3, 4, 1]");
    assert_eq!(error_name(call_on_place(&mut l, M::Shuffle, &[])), errors::METHOD_ERROR);
    assert_eq!(error_name(shuffle(&mut Value::Null, |_| 0)), errors::NULL_METHOD_ERROR);
}

#[test]
fn sorting_by_keys() {
    let int = TypeValue::new(TypeBytecode::Int, false);
    let i = |v: i64| Value::Integer(Some(v));
    let mut l = list(vec![i(10), i(11), i(20), i(21)], int);
    // Elements with the same key keep their order.
    sort_by_keys(&mut l, vec![i(1), i(0), i(1), i(0)]).unwrap();
    assert_eq!(repr(&el(l.clone())), "[11, 21, 10, 20]");
    assert_eq!(error_name(sort_by_keys(&mut l, vec![i(1)])), errors::METHOD_ERROR);
    let mixed = vec![i(1), Value::string("a"), i(2), i(3)];
    assert_eq!(error_name(sort_by_keys(&mut l, mixed)), errors::TYPE_ERROR);
    assert_eq!(repr(&el(l.clone())), "[11, 21, 10, 20]", "a failure leaves the list as it was");
    assert_eq!(error_name(sort_by_keys(&mut Value::Null, vec![])), errors::NULL_METHOD_ERROR);
    assert_eq!(error_name(call_on_place(&mut l, M::SortBy, &[])), errors::METHOD_ERROR);
}

#[test]
fn strings() {
    let mut s = Value::string("ab");
    call_on_place(&mut s, M::Push, &[el(Value::string("cd"))]).unwrap();
    call_on_place(&mut s, M::Push, &[el(Value::Character(Some('é' as u32)))]).unwrap();
    assert_eq!(s, Value::string("abcdé"));
    assert_eq!(call_on_place(&mut s, M::Pop, &[]).unwrap().value, Value::Character(Some('é' as u32)));
    assert_eq!(s, Value::string("abcd"));
    assert_eq!(error_name(call_on_place(&mut s, M::Push, &[el(Value::Integer(Some(1)))])), errors::TYPE_ERROR);
    call_on_place(&mut s, M::Insert, &[el(Value::Integer(Some(0))), el(Value::string("x"))]).unwrap();
    assert!(matches!(&s, Value::String(Some(t)) if t.starts_with('x')));
    call_on_place(&mut s, M::Clear, &[]).unwrap();
    assert_eq!(s, Value::string(""));
    assert_eq!(error_name(call_on_place(&mut s, M::Pop, &[])), errors::INDEX_OUT_OF_BOUNDS_ERROR);
    let mut null = Value::String(None);
    assert_eq!(error_name(call_on_place(&mut null, M::Push, &[el(Value::string("x"))])), errors::NULL_METHOD_ERROR);
}

#[test]
fn dicts() {
    let mut entries = std::collections::HashMap::new();
    entries.insert(DictKey::String("a".into()), Value::Integer(Some(1)));
    entries.insert(DictKey::String("b".into()), Value::Integer(Some(2)));
    let mut d = Value::Dict(Box::new(DictValue {
        key_type: TypeValue::new(TypeBytecode::String, false),
        value_type: TypeValue::new(TypeBytecode::Int, false),
        entries: Some(entries),
    }));
    assert_eq!(call_on_place(&mut d, M::Remove, &[el(Value::string("a"))]).unwrap().value, Value::Integer(Some(1)));
    // A missing key gives `null`.
    assert_eq!(call_on_place(&mut d, M::Remove, &[el(Value::string("a"))]).unwrap().value, Value::Integer(None));
    assert_eq!(error_name(call_on_place(&mut d, M::Remove, &[el(Value::Float(Some(1.0)))])), errors::TYPE_ERROR);
    call_on_place(&mut d, M::Clear, &[]).unwrap();
    assert_eq!(call_on_place(&mut d, M::Clear, &[]).unwrap().value, Value::Null);
    assert!(matches!(&d, Value::Dict(d) if d.entries.as_ref().is_some_and(|e| e.is_empty())));
}

#[test]
fn extending_filling_and_merging() {
    let float = TypeValue::new(TypeBytecode::Float, false);
    let int = TypeValue::new(TypeBytecode::Int, false);
    let mut l = list(vec![Value::Float(Some(1.0))], float.clone());
    let ints = list(vec![Value::Integer(Some(2)), Value::Integer(Some(3))], int.clone());
    call_on_place(&mut l, M::Extend, &[el(ints)]).unwrap();
    assert_eq!(repr(&el(l.clone())), "[1.0, 2.0, 3.0]");
    // A list that does not convert leaves the receiver as it was.
    let mixed = list(vec![Value::Integer(Some(4)), Value::string("x")], TypeValue::new(TypeBytecode::Any, true));
    assert_eq!(error_name(call_on_place(&mut l, M::Extend, &[el(mixed)])), errors::TYPE_ERROR);
    assert_eq!(repr(&el(l.clone())), "[1.0, 2.0, 3.0]");
    assert_eq!(error_name(call_on_place(&mut l, M::Extend, &[el(Value::Integer(Some(1)))])), errors::TYPE_ERROR);
    call_on_place(&mut l, M::Fill, &[el(Value::Integer(Some(0)))]).unwrap();
    assert_eq!(repr(&el(l.clone())), "[0.0, 0.0, 0.0]");
    assert_eq!(error_name(call_on_place(&mut l, M::Fill, &[el(Value::Null)])), errors::NULLABILITY_ERROR);

    let dict = |pairs: &[(&str, i64)]| {
        let entries = pairs.iter().map(|(k, v)| (DictKey::String((*k).into()), Value::Integer(Some(*v)))).collect();
        Value::Dict(Box::new(DictValue {
            key_type: TypeValue::new(TypeBytecode::String, false),
            value_type: int.clone(),
            entries: Some(entries),
        }))
    };
    let mut d = dict(&[("a", 1), ("b", 2)]);
    call_on_place(&mut d, M::Merge, &[el(dict(&[("b", 20), ("c", 30)]))]).unwrap();
    let Value::Dict(merged) = &d else { unreachable!() };
    let entries = merged.entries.as_ref().unwrap();
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[&DictKey::String("b".into())], Value::Integer(Some(20)));
    assert_eq!(error_name(call_on_place(&mut d, M::Merge, &[el(Value::Null)])), errors::NULLABILITY_ERROR);
    assert_eq!(error_name(call_on_place(&mut d, M::Extend, &[el(Value::Null)])), errors::METHOD_ERROR);
}

#[test]
fn lists_changed_since_0_14() {
    let int = TypeValue::new(TypeBytecode::Int, false);
    let ints = |values: &[i64]| list(values.iter().map(|v| Value::Integer(Some(*v))).collect(), int.clone());
    let i = |v: i64| el(Value::Integer(Some(v)));
    let mut l = ints(&[1, 2, 3, 2]);
    assert_eq!(call_on_place(&mut l, M::RemoveValue, &[i(2)]).unwrap().value, Value::Boolean(Some(true)));
    assert_eq!(call_on_place(&mut l, M::RemoveValue, &[i(9)]).unwrap().value, Value::Boolean(Some(false)));
    assert_eq!(repr(&el(l.clone())), "[1, 3, 2]");
    call_on_place(&mut l, M::Swap, &[i(0), i(-1)]).unwrap();
    assert_eq!(repr(&el(l.clone())), "[2, 3, 1]");
    call_on_place(&mut l, M::InsertAll, &[i(1), el(ints(&[7, 8]))]).unwrap();
    assert_eq!(repr(&el(l.clone())), "[2, 7, 8, 3, 1]");
    call_on_place(&mut l, M::RemoveRange, &[i(1), i(3)]).unwrap();
    assert_eq!(repr(&el(l.clone())), "[2, 3, 1]");
    assert_eq!(error_name(call_on_place(&mut l, M::RemoveRange, &[i(2), i(1)])), errors::INDEX_OUT_OF_BOUNDS_ERROR);
    call_on_place(&mut l, M::Resize, &[i(5), i(0)]).unwrap();
    assert_eq!(repr(&el(l.clone())), "[2, 3, 1, 0, 0]");
    call_on_place(&mut l, M::Resize, &[i(1), i(0)]).unwrap();
    assert_eq!(repr(&el(l.clone())), "[2]");
    assert_eq!(error_name(call_on_place(&mut l, M::Resize, &[i(-1), i(0)])), errors::ARGUMENT_ERROR);
}
