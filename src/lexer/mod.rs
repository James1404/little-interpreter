pub mod token;

pub use crate::lexer::token::{Token, TokenType};

#[derive(Debug, Clone, Copy)]
pub struct Cursor {
    pub position: usize,
    pub start: usize,
    pub line: usize,
    pub column: usize,
}

pub struct Lexer<'a> {
    text: &'a [u8],
    tokens: Vec<Token<'a>>,

    cursor: Cursor,
}

impl<'a> Lexer<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text: text.as_bytes(),
            tokens: vec![],

            cursor: Cursor {
                position: 0,
                start: 0,
                line: 1,
                column: 1,
            },
        }
    }

    fn current(&self) -> u8 {
        self.text[self.cursor.position]
    }

    fn peek(&self) -> Option<u8> {
        if self.cursor.position + 1 < self.text.len() {
            Some(self.text[self.cursor.position + 1])
        } else {
            None
        }
    }

    fn append(&mut self, ty: TokenType) {
        let text = match std::str::from_utf8(&self.text[self.cursor.start..self.cursor.position]) {
            Ok(text) => text,
            Err(err) => panic!("{:?}", err),
        };

        let ty = if ty == TokenType::Ident {
            match token::KEYWORDS.get(text).cloned() {
                Some(ty) => ty,
                None => TokenType::Ident,
            }
        } else {
            ty
        };

        let len = self.cursor.position - self.cursor.start;

        let token = Token {
            text,
            ty,

            position: self.cursor.start,
            column: self.cursor.column - len,
            line: self.cursor.line,
            len,
        };

        self.tokens.push(token);
    }

    fn append_single(&mut self, ty: TokenType) {
        self.advance();
        self.append(ty);
    }

    fn append_single_or_next(&mut self, cond: u8, t: TokenType, f: TokenType) {
        self.advance();
        let tok = if self.advance_if(cond) { t } else { f };
        self.append(tok);
    }

    fn matches(&self, c: u8) -> bool {
        self.current() == c
    }

    fn advance(&mut self) {
        self.cursor.position += 1;
        self.cursor.column += 1;
    }

    fn advance_if(&mut self, cond: u8) -> bool {
        if self.matches(cond) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn eof(&self) -> bool {
        self.cursor.position >= self.text.len()
    }

    pub fn run(mut self) -> Vec<Token<'a>> {
        while self.cursor.position < self.text.len() {
            self.cursor.start = self.cursor.position;

            match self.current() {
                b'(' => self.append_single(TokenType::LParen),
                b')' => self.append_single(TokenType::RParen),
                b'{' => self.append_single(TokenType::LBrace),
                b'}' => self.append_single(TokenType::RBrace),
                b'[' => self.append_single(TokenType::LBracket),
                b']' => self.append_single(TokenType::RBracket),

                b'.' => self.append_single(TokenType::Dot),
                b',' => self.append_single(TokenType::Comma),

                b':' => self.append_single(TokenType::Colon),
                b';' => self.append_single(TokenType::Semicolon),

                b'+' => self.append_single_or_next(b'=', TokenType::PlusEq, TokenType::Plus),
                b'-' => self.append_single_or_next(b'=', TokenType::MinusEq, TokenType::Minus),
                b'*' => self.append_single_or_next(b'=', TokenType::MulEq, TokenType::Asterix),

                b'/' => {
                    self.advance();

                    match self.current() {
                        b'/' => {
                            while !self.matches(b'\n') {
                                self.advance();
                            }
                        }
                        b'*' => todo!("Add multiline comments"),
                        b'=' => self.append_single(TokenType::DivEq),
                        _ => self.append(TokenType::Slash),
                    }
                }

                b'>' => self.append_single_or_next(b'=', TokenType::LessEq, TokenType::Greater),
                b'<' => self.append_single_or_next(b'=', TokenType::GreaterEq, TokenType::Less),

                b'=' => self.append_single_or_next(b'=', TokenType::EqEq, TokenType::Equal),
                b'!' => self.append_single_or_next(b'=', TokenType::NotEq, TokenType::Not),

                b'"' => {
                    self.advance();

                    while self.current() != b'"' {
                        self.advance();
                    }

                    self.cursor.position += 1;
                    self.append(TokenType::String);

                    self.advance();
                }

                b' ' | b'\t' => self.advance(),
                b'\n' | b'\r' => {
                    self.advance();
                    self.cursor.line += 1;
                    self.cursor.column = 1;
                }

                c if c.is_ascii_digit() => {
                    self.advance();

                    let mut ty = TokenType::Int;

                    while !self.eof() {
                        match self.current() {
                            b'.' => ty = TokenType::Float,
                            c if c.is_ascii_digit() => {}
                            _ => break,
                        }

                        self.advance();
                    }

                    self.append(ty);
                }
                c if c.is_ascii_alphabetic() || c == b'_' => {
                    self.advance();

                    while !self.eof() {
                        match self.current() {
                            b'_' => {}
                            c if c.is_ascii_alphanumeric() => {}
                            _ => break,
                        }

                        self.advance();
                    }

                    self.append(TokenType::Ident);
                }

                c => panic!(
                    "Not implemented for character '{}'",
                    std::str::from_utf8(std::slice::from_ref(&c)).unwrap()
                ),
            }
        }

        self.tokens
    }
}
