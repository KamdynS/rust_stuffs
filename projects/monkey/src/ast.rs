use crate::Token;

#[derive(Default)]
pub struct Program {
    pub statements: Vec<Statement>,
}
pub enum Expression {
    Identifier(String),
}
pub enum Statement {
    Let {
        name: String,
        value: Option<Expression>,
    },
    Return {
        value: Option<Expression>,
    },
    Expression {
        name: String,
        expression: Option<Expression>,
    },
}
