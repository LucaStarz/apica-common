use crate::bytecodes::{BuiltinMethodBytecode, TypeBytecode};
use crate::operations::repr;
use crate::results::Element;
use crate::values::{ListValue, TypeValue, Value};
use crate::values::dict_value::DictKey;
use super::{call_method, group_by_keys};

fn ints(values: &[i64]) -> Vec<Value> {
    values.iter().map(|v| Value::Integer(Some(*v))).collect()
}

fn list(items: Vec<Value>, kind: TypeBytecode) -> Element {
    Element::init(Value::List(Box::new(ListValue { items: Some(items), r#type: TypeValue::new(kind, true) })))
}

fn distinct(list: &Element) -> String {
    repr(&call_method(list, BuiltinMethodBytecode::Distinct, &[]).unwrap())
}

#[test]
fn distinct_keeps_the_first_of_the_equal_elements() {
    assert_eq!(distinct(&list(ints(&[3, 1, 3, 2, 1]), TypeBytecode::Int)), "[3, 1, 2]");
    let floats = [0.5, 1.0, 0.5].map(|v| Value::Float(Some(v))).to_vec();
    assert_eq!(distinct(&list(floats, TypeBytecode::Float)), "[0.5, 1.0]");
    let nulls = vec![Value::Integer(None), Value::Integer(Some(1)), Value::Integer(None)];
    assert_eq!(distinct(&list(nulls, TypeBytecode::Int)), "[null, 1]");
    let mixed = vec![Value::Integer(Some(1)), Value::UnsignedInteger(Some(1)), Value::string("1")];
    assert_eq!(distinct(&list(mixed, TypeBytecode::Any)), "[1, 1]");
}

#[test]
fn groups_keep_the_order_of_the_list() {
    let int = TypeValue::new(TypeBytecode::Int, false);
    let keys = ["a", "b", "a"].map(Value::string).to_vec();
    let text = TypeValue::new(TypeBytecode::String, false);
    let Ok(Value::Dict(groups)) = group_by_keys(ints(&[1, 2, 3]), keys, int.clone(), text) else {
        panic!("expected a dict");
    };
    let entries = groups.entries.unwrap();
    assert_eq!(crate::operations::repr_value(&entries[&DictKey::String("a".into())]), "[1, 3]");
    assert_eq!(entries.len(), 2);
    assert!(group_by_keys(ints(&[1]), vec![Value::Null], int.clone(), int).is_err());
}

fn call(receiver: Value, method: BuiltinMethodBytecode, args: &[Value]) -> String {
    let args: Vec<Element> = args.iter().cloned().map(Element::init).collect();
    match call_method(&Element::init(receiver), method, &args) {
        Ok(result) => repr(&result),
        Err(signal) => format!("error {}", crate::operations::repr_value(&signal.value)),
    }
}

#[test]
fn lists_read_since_0_14() {
    use BuiltinMethodBytecode as M;
    let l = || list(ints(&[3, 1, 2]), TypeBytecode::Int).value;
    let i = |v: i64| Value::Integer(Some(v));
    assert_eq!(call(l(), M::GetOr, &[i(1), i(0)]), "1");
    assert_eq!(call(l(), M::GetOr, &[i(-1), i(0)]), "2");
    assert_eq!(call(l(), M::GetOr, &[i(5), i(0)]), "0");
    assert_eq!(call(l(), M::GetOr, &[i(-4), i(9)]), "9");
    assert_eq!(call(l(), M::Reversed, &[]), "[2, 1, 3]");
    assert_eq!(call(l(), M::Sorted, &[]), "[1, 2, 3]");
    let other = list(ints(&[2, 5, 5]), TypeBytecode::Int).value;
    assert_eq!(call(l(), M::Union, std::slice::from_ref(&other)), "[3, 1, 2, 5]");
    assert_eq!(call(l(), M::Intersect, std::slice::from_ref(&other)), "[2]");
    assert_eq!(call(l(), M::Except, std::slice::from_ref(&other)), "[3, 1]");
}

#[test]
fn texts_since_0_14() {
    use BuiltinMethodBytecode as M;
    let s = Value::string;
    let u = |v: u64| Value::UnsignedInteger(Some(v));
    assert_eq!(call(s("élan vital"), M::Capitalize, &[]), "Élan vital");
    assert_eq!(call(s("l'ÉTÉ est LÀ"), M::ToTitleCase, &[]), "L'été Est Là");
    assert_eq!(call(s("abc"), M::Reversed, &[]), "cba");
    assert_eq!(call(s("a\r\nb\n"), M::Lines, &[]), "[a, b]");
    assert_eq!(call(s("  un  deux\ttrois "), M::Words, &[]), "[un, deux, trois]");
    assert_eq!(call(s("item_12"), M::RemovePrefix, &[s("item_")]), "12");
    assert_eq!(call(s("item_12"), M::RemoveSuffix, &[s("x")]), "item_12");
    assert_eq!(call(s("a-b-c"), M::ReplaceFirst, &[s("-"), s("+")]), "a+b-c");
    assert_eq!(call(s("abc12"), M::IsAlphanumeric, &[]), "true");
    assert_eq!(call(s("AB-1"), M::IsUpper, &[]), "true");
    assert_eq!(call(s("12"), M::IsLower, &[]), "false");
    assert_eq!(call(s("Hello"), M::EqualsIgnoreCase, &[s("hELLO")]), "true");
    assert_eq!(call(s("été"), M::Compare, &[s("etude")]), "-1");
    assert_eq!(call(s("Zoé"), M::Compare, &[s("zoe")]), "1");
    assert_eq!(call(s("b"), M::Compare, &[s("b")]), "0");
    assert_eq!(call(Value::Character(Some(65)), M::CodePoint, &[]), "65");
    assert_eq!(call(s("abcdef"), M::Truncate, &[u(3)]), "abc");
    assert_eq!(call(s("ab"), M::Center, &[u(5), s("*")]), "*ab**");
    assert_eq!(call(s("2026-12-17"), M::Matches, &[s(r"\d{4}-\d\d-\d\d")]), "true");
    assert_eq!(call(s("x2026-12-17"), M::Matches, &[s(r"\d{4}-\d\d-\d\d")]), "false");
    assert_eq!(call(s("a1b22c333"), M::FindAll, &[s(r"\d+")]), "[1, 22, 333]");
    assert!(call(s("a"), M::Matches, &[s("(")]).starts_with("error"));
}

#[test]
fn members_go_round() {
    use BuiltinMethodBytecode as M;
    let u = |v: u64| Value::UnsignedInteger(Some(v));
    let members = Value::List(Box::new(ListValue {
        items: Some(vec![u(0), u(4), u(9)]),
        r#type: TypeValue::new(TypeBytecode::UnsignedInt, false),
    }));
    assert_eq!(call(u(4), M::Next, std::slice::from_ref(&members)), "9");
    assert_eq!(call(u(9), M::Next, std::slice::from_ref(&members)), "0");
    assert_eq!(call(u(0), M::Previous, std::slice::from_ref(&members)), "9");
    assert!(call(u(5), M::Next, &[members]).starts_with("error"));
}
