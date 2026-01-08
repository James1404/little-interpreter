use derive_more::Display;

use super::expression::{AssignmentExpr, Expression};

#[derive(Debug, Clone, Display)]
pub enum Statement {
    Block(BlockStatement),

    If(IfStatement),
    While(WhileStatement),
    For(ForStatement),

    Return(ReturnStatement),
    Continue,
    Break,

    Expression(Expression),
}

#[derive(Debug, Clone, Display)]
#[display("{statements:?}")]
pub struct BlockStatement {
    pub statements: Vec<Statement>,
}

#[derive(Debug, Clone, Display)]
#[display("if {cond} then\n{then}\nelse\n{otherwise}")]
pub struct IfStatement {
    pub cond: Expression,
    pub then: BlockStatement,
    pub otherwise: BlockStatement,
}

#[derive(Debug, Clone, Display)]
#[display("while {cond} then\n{then}")]
pub struct WhileStatement {
    pub cond: Expression,
    pub then: BlockStatement,
}

#[derive(Debug, Clone, Display)]
#[display("for {init}; {cond}; {incr};\n{then}")]
pub struct ForStatement {
    pub init: AssignmentExpr,
    pub cond: Expression,
    pub incr: AssignmentExpr,
    pub then: BlockStatement,
}

#[derive(Debug, Clone, Display)]
#[display("return {_0}")]
pub struct ReturnStatement(pub Expression);
