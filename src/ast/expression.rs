use derive_more::Display;

#[derive(Debug, Clone, Copy, Display)]
pub enum BinOp {
    #[display("+")]
    Add,
    #[display("-")]
    Sub,
    #[display("*")]
    Mul,
    #[display("/")]
    Div,

    #[display("%")]
    Mod,

    #[display(">")]
    Greater,
    #[display(">=")]
    GreaterEq,
    #[display("<")]
    Less,
    #[display("<=")]
    LessEq,

    #[display("==")]
    Eq,
    #[display("!=")]
    NotEq,
}

impl BinOp {
    pub fn precedence(self) -> i32 {
        use BinOp::*;

        match self {
            Add => 1,
            Sub => 2,
            Mul => 3,
            Div => 4,
            Mod => 5,
            Less | LessEq | Greater | GreaterEq | Eq | NotEq => 6,
        }
    }
}

#[derive(Debug, Clone, Copy, Display)]
pub enum UnaryOp {
    #[display("!")]
    Not,
    #[display("-")]
    Negate,
}

#[derive(Debug, Clone, Display)]
pub enum Expression {
    #[display("{_0}")]
    Assignment(AssignmentExpr),
    #[display("{lhs} {op} {rhs}")]
    Binary {
        lhs: Box<Expression>,
        rhs: Box<Expression>,
        op: BinOp,
    },
    #[display("{op}{value}")]
    Unary { value: Box<Expression>, op: UnaryOp },
    #[display("{_0}")]
    Literal(Literal),
    #[display("{_0}")]
    Identifier(Identifier),
}

#[derive(Debug, Clone, Display)]
#[display("{_0}")]
pub struct Identifier(pub String);

#[derive(Debug, Clone, Display)]
#[display("{to} = {value}")]
pub struct AssignmentExpr {
    pub to: Box<Expression>,

    pub value: Box<Expression>,
}

#[derive(Debug, Clone, Display)]
pub enum Literal {
    Int(String),
    Float(String),
    String(String),
    Bool(bool),
}
