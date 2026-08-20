use crate::error::JsonError;

pub fn minify(input: &str) -> Result<String, JsonError> {
    let mut parser = Parser {
        bytes: input.as_bytes(),
        pos: 0,
        out: Vec::with_capacity(input.len()),
    };
    parser.skip_ws();
    parser.value()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(JsonError::TrailingData { offset: parser.pos });
    }
    String::from_utf8(parser.out).map_err(|_| JsonError::InvalidUtf8)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    out: Vec<u8>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.pos += 1;
        Some(byte)
    }

    fn copy_next(&mut self) {
        if let Some(byte) = self.bump() {
            self.out.push(byte);
        }
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, expected: u8) -> Result<(), JsonError> {
        let offset = self.pos;
        match self.bump() {
            Some(found) if found == expected => {
                self.out.push(found);
                Ok(())
            }
            found => Err(JsonError::ExpectedByte { expected, found, offset }),
        }
    }

    fn value(&mut self) -> Result<(), JsonError> {
        match self.peek() {
            Some(b'{') => self.object(),
            Some(b'[') => self.array(),
            Some(b'\"') => self.string(),
            Some(b'-') | Some(b'0'..=b'9') => self.number(),
            Some(b't') => self.literal(b"true"),
            Some(b'f') => self.literal(b"false"),
            Some(b'n') => self.literal(b"null"),
            Some(_) => Err(JsonError::ExpectedValue { offset: self.pos }),
            None => Err(JsonError::UnexpectedEof),
        }
    }

    fn object(&mut self) -> Result<(), JsonError> {
        self.expect(b'{')?;
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.expect(b'}')?;
            return Ok(());
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'\"') {
                return Err(JsonError::ExpectedKey { offset: self.pos });
            }
            self.string()?;
            self.skip_ws();
            self.expect(b':')?;
            self.skip_ws();
            self.value()?;
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.expect(b',')?;
                    self.skip_ws();
                }
                Some(b'}') => {
                    self.expect(b'}')?;
                    break;
                }
                Some(_) => return Err(JsonError::ExpectedObjectSeparator { offset: self.pos }),
                None => return Err(JsonError::UnexpectedEof),
            }
        }
        Ok(())
    }

    fn array(&mut self) -> Result<(), JsonError> {
        self.expect(b'[')?;
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.expect(b']')?;
            return Ok(());
        }
        loop {
            self.skip_ws();
            self.value()?;
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.expect(b',')?;
                    self.skip_ws();
                }
                Some(b']') => {
                    self.expect(b']')?;
                    break;
                }
                Some(_) => return Err(JsonError::ExpectedArraySeparator { offset: self.pos }),
                None => return Err(JsonError::UnexpectedEof),
            }
        }
        Ok(())
    }

    fn string(&mut self) -> Result<(), JsonError> {
        self.expect(b'\"')?;
        loop {
            let offset = self.pos;
            let Some(byte) = self.bump() else {
                return Err(JsonError::UnclosedString { offset });
            };
            match byte {
                b'\"' => {
                    self.out.push(byte);
                    return Ok(());
                }
                b'\\' => {
                    self.out.push(byte);
                    let escape_offset = self.pos;
                    let Some(escaped) = self.bump() else {
                        return Err(JsonError::UnclosedString { offset: escape_offset });
                    };
                    match escaped {
                        b'\"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => self.out.push(escaped),
                        b'u' => {
                            self.out.push(escaped);
                            for _ in 0..4 {
                                let Some(hex) = self.bump() else {
                                    return Err(JsonError::InvalidEscape { offset: escape_offset });
                                };
                                if !hex.is_ascii_hexdigit() {
                                    return Err(JsonError::InvalidEscape { offset: escape_offset });
                                }
                                self.out.push(hex);
                            }
                        }
                        _ => return Err(JsonError::InvalidEscape { offset: escape_offset }),
                    }
                }
                0x00..=0x1f => return Err(JsonError::ControlCharacter { offset }),
                _ => self.out.push(byte),
            }
        }
    }

    fn number(&mut self) -> Result<(), JsonError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.copy_next();
        }
        match self.peek() {
            Some(b'0') => {
                self.copy_next();
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(JsonError::InvalidNumber { offset: start });
                }
            }
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.copy_next();
                }
            }
            _ => return Err(JsonError::InvalidNumber { offset: start }),
        }
        if self.peek() == Some(b'.') {
            self.copy_next();
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(JsonError::InvalidNumber { offset: start });
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.copy_next();
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.copy_next();
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.copy_next();
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(JsonError::InvalidNumber { offset: start });
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.copy_next();
            }
        }
        Ok(())
    }

    fn literal(&mut self, text: &[u8]) -> Result<(), JsonError> {
        for &expected in text {
            let offset = self.pos;
            match self.bump() {
                Some(found) if found == expected => self.out.push(found),
                Some(found) => return Err(JsonError::ExpectedByte { expected, found: Some(found), offset }),
                None => return Err(JsonError::UnexpectedEof),
            }
        }
        Ok(())
    }
}
