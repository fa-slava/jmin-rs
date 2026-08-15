use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonError {
    UnexpectedEof,
    InvalidUtf8,
    ExpectedValue { offset: usize },
    ExpectedByte { expected: u8, found: Option<u8>, offset: usize },
    ExpectedKey { offset: usize },
    ExpectedObjectSeparator { offset: usize },
    ExpectedArraySeparator { offset: usize },
    TrailingData { offset: usize },
    InvalidNumber { offset: usize },
    InvalidEscape { offset: usize },
    ControlCharacter { offset: usize },
    UnclosedString { offset: usize },
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsonError::UnexpectedEof => write!(f, "unexpected end of input"),
            JsonError::InvalidUtf8 => write!(f, "output was not valid UTF-8"),
            JsonError::ExpectedValue { offset } => write!(f, "expected a JSON value at byte {offset}"),
            JsonError::ExpectedByte { expected, found, offset } => match found {
                Some(byte) => write!(f, "expected '{}' at byte {offset}, found '{}'", *expected as char, *byte as char),
                None => write!(f, "expected '{}' at byte {offset}, found end of input", *expected as char),
            },
            JsonError::ExpectedKey { offset } => write!(f, "expected an object key at byte {offset}"),
            JsonError::ExpectedObjectSeparator { offset } => write!(f, "expected ',' or '}}' at byte {offset}"),
            JsonError::ExpectedArraySeparator { offset } => write!(f, "expected ',' or ']' at byte {offset}"),
            JsonError::TrailingData { offset } => write!(f, "unexpected data after JSON value at byte {offset}"),
            JsonError::InvalidNumber { offset } => write!(f, "invalid number at byte {offset}"),
            JsonError::InvalidEscape { offset } => write!(f, "invalid string escape at byte {offset}"),
            JsonError::ControlCharacter { offset } => write!(f, "unescaped control character at byte {offset}"),
            JsonError::UnclosedString { offset } => write!(f, "unclosed string starting near byte {offset}"),
        }
    }
}

impl std::error::Error for JsonError {}
