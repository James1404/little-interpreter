use crate::{
    ast::{
        expression::{BinOp, Identifier},
        AST,
    },
    lexer::{Token, TokenType},
};

#[derive(Debug, Clone, Copy)]
struct Cursor<'src> {
    position: usize,
    tokens: &'src [Token<'src>],
}

impl<'a> Cursor<'a> {
    fn new(tokens: &'a Vec<Token<'a>>) -> Self {
        Self {
            position: 0,
            tokens: tokens.as_slice(),
        }
    }

    fn eof(self) -> bool {
        self.position >= self.tokens.len()
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    fn current(self) -> Token<'a> {
        self.tokens[self.position]
    }

    fn get_advance(&mut self) -> Token<'a> {
        let t = self.current();
        self.advance();
        t
    }

    fn matches(self, expected: TokenType) -> bool {
        if self.eof() {
            return false;
        }

        self.current().ty == expected
    }

    fn matches_many(self, expected: &[TokenType]) -> bool {
        if self.eof() {
            return false;
        }

        expected.contains(&self.current().ty)
    }

    fn advance_if(&mut self, expected: TokenType) -> bool {
        if self.eof() {
            return false;
        }

        match self.tokens.get(self.position) {
            Some(tok) => {
                if tok.ty == expected {
                    self.position += 1;
                    true
                } else {
                    false
                }
            }
            None => false,
        }
    }

    fn advance_if_many(&mut self, expected: &[TokenType]) -> bool {
        if self.eof() {
            return false;
        }

        match self.tokens.get(self.position) {
            Some(tok) => {
                if expected.contains(&tok.ty) {
                    self.position += 1;
                    true
                } else {
                    false
                }
            }
            None => false,
        }
    }

    #[must_use]
    fn expects(&mut self, expected: TokenType) -> Result<'a, ()> {
        let token = self.current();

        if !self.advance_if(expected) {
            return Err(ParserError::Msg {
                msg: format!("Expected \"{expected}\" got \"{token}\""),
                token,
            });
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub enum ParserError<'src> {
    Many(Vec<ParserError<'src>>),
    Msg { msg: String, token: Token<'src> },
}

impl<'src> ParserError<'src> {
    pub fn error(&self) {
        match self {
            ParserError::Many(errs) => errs.iter().for_each(|err| err.error()),
            ParserError::Msg { msg, token } => {
                eprintln!("[{}; {}] {}", token.line, token.column, msg);
            }
        }
    }
}

pub type Result<'src, T> = std::result::Result<T, ParserError<'src>>;

enum Operator {
    Binary(BinOp),
    Assign,
    AssignAnd(BinOp),
    // Cast,
}

impl From<TokenType> for Option<Operator> {
    fn from(value: TokenType) -> Self {
        use Operator::*;
        match value {
            TokenType::Plus => Some(Binary(BinOp::Add)),
            TokenType::Minus => Some(Binary(BinOp::Sub)),
            TokenType::Asterix => Some(Binary(BinOp::Mul)),
            TokenType::Slash => Some(Binary(BinOp::Div)),

            TokenType::Less => Some(Binary(BinOp::Less)),
            TokenType::LessEq => Some(Binary(BinOp::LessEq)),
            TokenType::Greater => Some(Binary(BinOp::Greater)),
            TokenType::GreaterEq => Some(Binary(BinOp::GreaterEq)),

            TokenType::EqEq => Some(Binary(BinOp::Eq)),
            TokenType::NotEq => Some(Binary(BinOp::NotEq)),

            TokenType::Equal => Some(Assign),

            TokenType::PlusEq => Some(AssignAnd(BinOp::Add)),
            TokenType::MinusEq => Some(AssignAnd(BinOp::Sub)),
            TokenType::MulEq => Some(AssignAnd(BinOp::Mul)),
            TokenType::DivEq => Some(AssignAnd(BinOp::Div)),

            _ => None,
        }
    }
}

impl Operator {
    fn precedence(&self) -> i32 {
        use Operator::*;

        match self {
            Binary(op) => op.precedence(),
            Assign | AssignAnd(_) => 0,
        }
    }
}

pub struct Parser<'src> {
    cursor: Cursor<'src>,
    ast: AST,
}

impl<'src> Parser<'src> {
    pub fn new(tokens: &'src Vec<Token<'src>>) -> Self {
        Self {
            cursor: Cursor::new(tokens),
            ast: AST { toplevel: vec![] },
        }
    }

    fn advance_alloc_ok<T>(&mut self, t: T) -> Result<'src, Box<T>> {
        self.cursor.advance();
        Ok(Box::new(t))
    }

    fn parse_ident(&mut self) -> Result<'src, Identifier> {
        let token = self.cursor.current();
        self.cursor.expects(TokenType::Ident)?;

        Ok(Identifier(token.text.to_string()))
    }

    pub fn run(mut self) -> AST {
        self.ast
    }
}
