#[path = "../src/error.rs"]
mod error;
#[path = "../src/parser.rs"]
mod parser;

use error::JsonError;
use parser::minify;

#[test]
fn rejects_invalid_escape() {
    let input = r#"{"a":"\q"}"#;
    assert!(matches!(
        minify(input).unwrap_err(),
        JsonError::InvalidEscape { .. }
    ));
}

#[test]
fn rejects_unclosed_object() {
    let input = r#"{"a":1"#;
    assert!(matches!(
        minify(input).unwrap_err(),
        JsonError::UnexpectedEof
    ));
}

#[test]
fn rejects_missing_colon() {
    let input = r#"{"a" 1}"#;
    assert!(matches!(
        minify(input).unwrap_err(),
        JsonError::ExpectedByte { .. }
    ));
}
