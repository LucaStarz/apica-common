use BuiltinFunctionBytecode as B;
use crate::bytecodes::BuiltinFunctionBytecode;
use crate::operations::repr;
use crate::results::Element;
use crate::values::Value;
use super::{call, decode_base64, encode_base64, parse_color};
use super::json::{JsonParser, write_json};

fn run(bytecode: BuiltinFunctionBytecode, args: &[Value]) -> String {
    let args: Vec<Element> = args.iter().cloned().map(Element::init).collect();
    match call(bytecode, &args) {
        Ok(result) => repr(&result),
        Err(signal) => format!("error {}", crate::operations::repr_value(&signal.value)),
    }
}

#[test]
fn colors_as_text() {
    assert_eq!(parse_color("#FF8800"), Some(0xFFFF_8800));
    assert_eq!(parse_color("f80"), Some(0xFFFF_8800));
    assert_eq!(parse_color("#11223344"), Some(0x4411_2233));
    assert_eq!(parse_color("#12345"), None);
    assert_eq!(parse_color("#GG0000"), None);
    assert_eq!(run(B::ColorToHex, &[Value::UnsignedInteger(Some(0xFFFF_8800))]), "#FF8800");
    assert_eq!(run(B::ColorToHex, &[Value::UnsignedInteger(Some(0x80FF_8800))]), "#FF880080");
}

#[test]
fn paths() {
    let s = Value::string;
    assert_eq!(run(B::JoinPath, &[s("saves/"), s("/slot1"), s("data.txt")]), "saves/slot1/data.txt");
    assert_eq!(run(B::GetFileName, &[s("a/b/c.png")]), "c.png");
    assert_eq!(run(B::GetFileExtension, &[s("a/b/c.tar.gz")]), "gz");
    assert_eq!(run(B::GetFileExtension, &[s(".hidden")]), "");
    assert_eq!(run(B::GetParentPath, &[s("a/b/c.png")]), "a/b");
    assert_eq!(run(B::GetParentPath, &[s("c.png")]), "");
}

#[test]
fn json() {
    let s = Value::string;
    let parsed = run(B::ParseJSON, &[s(r#"{"name": "Apica", "levels": [1, 2.5, true, null], "nested": {"a": "é\n"}}"#)]);
    assert!(parsed.contains("Apica") && parsed.contains("[1, 2.5, true, null]"), "{parsed}");
    assert!(run(B::ParseJSON, &[s("[1, 2")]).starts_with("error"));
    assert!(run(B::ParseJSON, &[s("[1] x")]).starts_with("error"));
    let mut parser = JsonParser { bytes: br#"{"b": [1, "x\"y"], "a": 1.5}"#, at: 0, depth: 0 };
    let value = parser.document().unwrap();
    let mut out = String::new();
    write_json(&value, &mut out, 0).unwrap();
    assert_eq!(out, r#"{"a":1.5,"b":[1,"x\"y"]}"#);
    assert!(run(B::ParseJSON, &[s(&"[".repeat(200))]).starts_with("error"));
}

#[test]
fn csv() {
    let s = Value::string;
    assert_eq!(run(B::ParseCSV, &[s("a,b\n\"c,d\",\"e\"\"f\"\r\n\n1,"), s(",")]), "[[a, b], [c,d, e\"f], [1, ]]");
    assert!(run(B::ParseCSV, &[s("a"), s(";;")]).starts_with("error"));
}

#[test]
fn base64_compression_and_hashes() {
    assert_eq!(encode_base64(b"Apica!"), "QXBpY2Eh");
    assert_eq!(encode_base64(b"ab"), "YWI=");
    assert_eq!(decode_base64("YWI="), Some(b"ab".to_vec()));
    assert_eq!(decode_base64("YW=I"), None);
    let s = Value::string;
    let text = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa éé";
    let compressed = run(B::Compress, &[s(text)]);
    assert!(compressed.len() < text.len());
    assert_eq!(run(B::Decompress, &[s(&compressed)]), text);
    assert_eq!(run(B::Decompress, &[s("not base64!")]), "null");
    assert_eq!(
        run(B::HashText, &[s("abc")]),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(run(B::FromCodePoint, &[Value::UnsignedInteger(Some(233))]), "é");
    assert_eq!(run(B::FromCodePoint, &[Value::UnsignedInteger(Some(0xD800))]), "null");
}
