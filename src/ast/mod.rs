use std::fmt::Display;

use derive_more::Display;
use statement::BlockStatement;

pub mod expression;
pub mod statement;

pub struct AST {
    pub toplevel: Vec<TopLevelStatement>,
}

#[derive(Display)]
pub enum TopLevelStatement {
    Function(FunctionDecl),
    Struct(StructDecl),
}

pub struct FunctionDecl {
    pub name: String,
    pub args: Vec<FunctionArg>,

    pub body: BlockStatement,
}

#[derive(Display)]
pub struct FunctionArg {
    pub name: String,
}

pub struct StructDecl {
    pub name: String,
    pub fields: Vec<String>,
}

#[derive(Display)]
#[display("Field: {_0}")]
pub struct StructField(pub String);

impl Display for AST {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for stmt in &self.toplevel {
            write!(f, "{}, ", stmt)?;
        }

        Ok(())
    }
}

impl Display for FunctionDecl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "fn {}(", self.name)?;
        for arg in &self.args {
            write!(f, "{}, ", arg)?;
        }
        writeln!(f, ") {{")?;

        writeln!(f, "{}", self.body)?;

        writeln!(f, "}}")
    }
}

impl Display for StructDecl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "struct {} {{", self.name)?;

        for field in &self.fields {
            write!(f, "{}", field)?;
        }

        writeln!(f, "}}")
    }
}
