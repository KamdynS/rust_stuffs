use crate::Lexer;
use crate::Token;

pub struct Program {
    statements: Vec<Statement>,
}
pub enum Expression {
    Identifier(Token),
}
pub enum Statement {
    Let {
        token: Token,
        value: Option<Expression>,
    },
}

pub struct Parser<'a> {
    curr: Token,
    peek: Token,
    lexer: Lexer<'a>,
    errors: Vec<String>,
}
