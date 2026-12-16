use crate::Token;

#[derive(Default)]
pub struct Program {
    pub statements: Vec<Statement>,
}

#[derive(Debug, PartialEq)]
pub enum Expression {
    Identifier(String),
    IntegerLiteral(i64),
    Prefix {
        operator: PrefixOperator,
        right: Box<Expression>,
    },
    Infix {
        left: Box<Expression>,
        operator: InfixOperator,
        right: Box<Expression>,
    },
}

#[derive(Debug, PartialEq)]
pub enum Statement {
    Let {
        name: String,
        value: Option<Expression>,
    },
    Return {
        value: Option<Expression>,
    },
    Expression {
        expression: Option<Expression>,
    },
}

#[derive(Debug, PartialEq)]
pub enum PrefixOperator {
    Bang,
    Minus,
}

impl TryFrom<&Token> for PrefixOperator {
    type Error = String;

    fn try_from(value: &Token) -> Result<Self, Self::Error> {
        match value {
            Token::Bang => Ok(PrefixOperator::Bang),
            Token::Minus => Ok(PrefixOperator::Minus),
            _ => Err(format!("{value:?} is not a prefix operator")),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum InfixOperator {
    Plus,
    Minus,
    Asterisk,
    Slash,
    Lt,
    Gt,
    Eq,
    NotEq,
}

impl TryFrom<&Token> for InfixOperator {
    type Error = String;

    fn try_from(value: &Token) -> Result<Self, Self::Error> {
        match value {
            Token::Plus => Ok(InfixOperator::Plus),
            Token::Minus => Ok(InfixOperator::Minus),
            Token::Asterisk => Ok(InfixOperator::Asterisk),
            Token::Slash => Ok(InfixOperator::Slash),
            Token::Lt => Ok(InfixOperator::Lt),
            Token::Gt => Ok(InfixOperator::Gt),
            Token::Eq => Ok(InfixOperator::Eq),
            Token::NotEq => Ok(InfixOperator::NotEq),
            _ => Err(format!("{value:?} is not an infix operator")),
        }
    }
}
