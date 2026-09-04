#[path = "../src/error.rs"]
mod error;
#[path = "../src/parser.rs"]
mod parser;

use error::JsonError;
use parser::minify;

#[test]
fn removes_whitespace_and_keeps_key_order() {
    let input = r#"{ "z": 1, "a": [ true, null ], "m": { "b": 2 } }"#;
    let output = minify(input).expect("valid JSON");
    assert_eq!(output, r#"{"z":1,"a":[true,null],"m":{"b":2}}"#);
}

#[test]
fn preserves_escaped_string_content() {
    let input = r#"{"note":"a\"b\u0041"}"#;
    assert_eq!(minify(input).unwrap(), input);
}

#[test]
fn handles_empty_containers() {
    assert_eq!(minify(" [ ] ").unwrap(), "[]");
    assert_eq!(minify(" { } ").unwrap(), "{}");
}

#[test]
fn rejects_trailing_comma() {
    assert!(matches!(
        minify("{\"a\":1,}").unwrap_err(),
        JsonError::ExpectedKey { .. }
    ));
}

#[test]
fn rejects_trailing_data() {
    assert!(matches!(
        minify("true false").unwrap_err(),
        JsonError::TrailingData { .. }
    ));
}

#[test]
fn rejects_invalid_number() {
    assert!(matches!(
        minify("01").unwrap_err(),
        JsonError::InvalidNumber { .. }
    ));
}

#[test]
fn rejects_unescaped_control_character() {
    let input = "{\"a\":\"line\nbreak\"}";
    assert!(matches!(
        minify(input).unwrap_err(),
        JsonError::ControlCharacter { .. }
    ));
}
