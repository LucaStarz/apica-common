use std::collections::HashMap;
use crate::bytecodes::TypeBytecode;
use crate::constants::errors;
use crate::values::{FunctionValue, ListValue, StructValue, TypeValue, Value};
use crate::values::dict_value::{DictKey, DictValue};
use super::{MAX_DEPTH, deserialize, serialize};

fn round_trip(value: Value) -> String {
    let text = serialize(&value).unwrap();
    assert_eq!(deserialize(&text).unwrap(), value, "{text}");
    text
}

fn list(ty: TypeValue, items: Vec<Value>) -> Value {
    Value::List(Box::new(ListValue { items: Some(items), r#type: ty }))
}

#[test]
fn scalars() {
    assert_eq!(round_trip(Value::Null), "null");
    assert_eq!(round_trip(Value::Integer(Some(-12))), "-12");
    assert_eq!(round_trip(Value::Integer(Some(i64::MIN))), i64::MIN.to_string());
    assert_eq!(round_trip(Value::UnsignedInteger(Some(u64::MAX))), format!("{}u", u64::MAX));
    assert_eq!(round_trip(Value::Float(Some(1.0))), "1.0");
    assert_eq!(round_trip(Value::Float(Some(-0.1))), "-0.1");
    assert_eq!(round_trip(Value::Float(Some(1e300))), "1e300");
    assert_eq!(round_trip(Value::Float(Some(f64::NEG_INFINITY))), "-inf");
    assert!(matches!(deserialize(&serialize(&Value::Float(Some(f64::NAN))).unwrap()), Ok(Value::Float(Some(f))) if f.is_nan()));
    assert_eq!(round_trip(Value::Boolean(Some(false))), "false");
    assert_eq!(round_trip(Value::Character(Some('\'' as u32))), r"'\''");
    assert_eq!(round_trip(Value::Character(Some(0xD800))), r"'\u{D800}'");
    assert_eq!(round_trip(Value::string("a \"b\"\n\\ é\u{1}")), r#""a \"b\"\n\\ é\u{1}""#);
    assert_eq!(round_trip(Value::Integer(None)), "null<int>");
    assert_eq!(round_trip(Value::String(None)), "null<string>");
}

#[test]
fn containers_and_structures() {
    let int = TypeValue::new(TypeBytecode::Int, false);
    let numbers = list(int.clone(), vec![Value::Integer(Some(1)), Value::Integer(Some(-2))]);
    assert_eq!(round_trip(numbers.clone()), "list<int!>[1, -2]");
    let nested = list(TypeValue::with_contained(TypeBytecode::List, false, vec![int.clone()]), vec![numbers]);
    assert_eq!(round_trip(nested), "list<list<int!>!>[list<int!>[1, -2]]");
    assert_eq!(round_trip(list(int.clone(), vec![])), "list<int!>[]");

    let mut entries = HashMap::new();
    entries.insert(DictKey::String("b".into()), Value::UnsignedInteger(Some(2)));
    entries.insert(DictKey::String("a".into()), Value::UnsignedInteger(None));
    let dict = Value::Dict(Box::new(DictValue {
        key_type: TypeValue::new(TypeBytecode::String, false),
        value_type: TypeValue::new(TypeBytecode::UnsignedInt, true),
        entries: Some(entries),
    }));
    assert_eq!(round_trip(dict), r#"dict<string!, uint>{"a": null<uint>, "b": 2u}"#);

    let player = Value::Struct(Box::new(StructValue {
        name: "src/game::Player".into(),
        fields: Some(vec![
            ("name".into(), Value::string("Ada")),
            ("position".into(), list(TypeValue::new(TypeBytecode::Float, false), vec![Value::Float(Some(1.5))])),
            ("friend".into(), Value::Struct(Box::new(StructValue { name: "src/game::Player".into(), fields: None }))),
        ]),
    }));
    assert_eq!(
        round_trip(player),
        r#"struct<src/game::Player>{name: "Ada", position: list<float!>[1.5], friend: null<struct<src/game::Player>>}"#
    );
    // Spaces and line breaks are allowed between the parts.
    assert_eq!(
        deserialize(" list < int! > [ 1 ,\n 2 ] ").unwrap(),
        list(int, vec![Value::Integer(Some(1)), Value::Integer(Some(2))])
    );
}

#[test]
fn values_that_cannot_be_serialized() {
    let function = Value::Function(Box::new(FunctionValue {
        address: Some(4),
        r#type: TypeValue::with_contained(TypeBytecode::Function, false, vec![TypeValue::new(TypeBytecode::Null, true)]),
    }));
    assert!(serialize(&function).is_err());
    assert!(serialize(&list(TypeValue::new(TypeBytecode::Any, true), vec![function])).is_err());
    assert!(serialize(&Value::Type(Box::new(TypeValue::new(TypeBytecode::Int, false)))).is_err());
    // A null function can: a structure may hold one.
    let null_function = Value::Function(Box::new(FunctionValue {
        address: None,
        r#type: TypeValue::with_contained(TypeBytecode::Function, false, vec![TypeValue::new(TypeBytecode::Null, true)]),
    }));
    assert_eq!(round_trip(null_function), "null<function<null>>");
}

#[test]
fn invalid_texts() {
    for text in [
        "", "nul", "12x", "-3u", "1.2.3", "\"abc", "'ab'", "''", "list<int!>[1, null]", "list<int!>[\"a\"]",
        "list<int!>[1", "dict<list<int!>!, int!>{}", "struct<>{}", "struct<A>{x: 1, x: 2}", "null<int!>", "1 2",
        "list<foo>[]", "dict<int!>{}", "\"\\q\"", "\"\\u{D800}\"",
    ] {
        let result = deserialize(text);
        assert!(result.is_err(), "`{text}` gave {result:?}");
        let Value::Error(e) = result.unwrap_err().value else { panic!("{text}") };
        assert_eq!(e.name.as_deref(), Some(errors::SERIALIZATION_ERROR), "{text}");
    }
    let deep = format!("{}{}", "list<any>[".repeat(MAX_DEPTH + 2), "]".repeat(MAX_DEPTH + 2));
    assert!(deserialize(&deep).is_err());
    // An `int` read into a `float` list is converted, like a pushed value.
    assert_eq!(
        deserialize("list<float!>[1]").unwrap(),
        list(TypeValue::new(TypeBytecode::Float, false), vec![Value::Float(Some(1.0))])
    );
}
