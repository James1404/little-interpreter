use std::fmt::Display;

use derive_more::Display;
use phf::phf_map;
use strum_macros::IntoStaticStr;

#[derive(Debug, Clone, Copy, PartialEq, Display, IntoStaticStr)]
pub enum TokenType {
    Ident,
    Int,
    Float,
    String,

    // Symbols
    Dot,
    Comma,
    Colon,
    Semicolon,

    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,

    Plus,
    Minus,
    Asterix,
    Slash,
    Percent,

    PlusEq,
    MinusEq,
    MulEq,
    DivEq,
    ModEq,

    Less,
    LessEq,
    Greater,
    GreaterEq,
    EqEq,
    NotEq,

    Equal,
    Not,

    // Keywords
    Begin,
    End,

    True,
    False,

    And,
    Or,

    If,
    Else,

    While,
    For,
    Break,
    Continue,

    Fn,

    Return,
}

pub static KEYWORDS: phf::Map<&'static str, TokenType> = phf_map!(
    "begin" => TokenType::Begin,
    "end" => TokenType::End,

    "if" => TokenType::If,
    "else" => TokenType::Else,

    "true" => TokenType::True,
    "false" => TokenType::False,

    "for" => TokenType::For,
    "while" => TokenType::While,

    "return" => TokenType::Return,

    "and" => TokenType::And,
    "or" => TokenType::Or,

    "fn" => TokenType::Fn,
);

#[derive(Debug, Clone, Copy)]
pub struct Token<'src> {
    pub ty: TokenType,
    pub text: &'src str,

    pub position: usize,
    pub column: usize,
    pub line: usize,

    pub len: usize,
}

impl<'src> Display for Token<'src> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text)
    }
}

impl Token<'_> {
    pub fn precedence(self) -> Option<i32> {
        match self.ty {
            TokenType::Plus => Some(1),
            TokenType::Minus => Some(2),
            TokenType::Asterix => Some(3),
            TokenType::Slash => Some(4),

            TokenType::Percent => Some(5),

            TokenType::Less
            | TokenType::LessEq
            | TokenType::Greater
            | TokenType::GreaterEq
            | TokenType::EqEq
            | TokenType::NotEq => Some(6),

            _ => None,
        }
    }
}
