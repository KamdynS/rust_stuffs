use crate::Token;
use std::fmt;

#[derive(Default)]
pub struct Program {
    pub statements: Vec<Statement>,
}

pub type Block = Vec<Statement>;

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
    Boolean(bool),
    If {
        condition: Box<Expression>,
        consequence: Block,
        alternative: Option<Block>,
    },
    FunctionLiteral {
        parameters: Vec<String>,
        body: Block,
    },
    Call {
        function: Box<Expression>,
        arguments: Vec<Expression>,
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
    Block(Block),
}

#[derive(Debug, PartialEq, Clone, Copy)]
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

#[derive(Debug, PartialEq, Clone, Copy)]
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

fn fmt_block(f: &mut fmt::Formatter<'_>, block: &Block) -> fmt::Result {
    for stmt in block {
        write!(f, "{stmt}")?;
    }
    Ok(())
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

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for stmt in &self.statements {
            write!(f, "{stmt}")?;
        }
        Ok(())
    }
}

impl fmt::Display for Statement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Statement::Let { name, value } => {
                write!(f, "let {name} = ")?;
                if let Some(expr) = value {
                    write!(f, "{expr}")?;
                }
                write!(f, ";")
            }
            Statement::Return { value } => {
                write!(f, "return")?;
                if let Some(expr) = value {
                    write!(f, " {expr}")?;
                }
                write!(f, ";")
            }
            Statement::Expression { expression } => {
                if let Some(expr) = expression {
                    write!(f, "{expr}")?;
                }
                Ok(())
            }
            Statement::Block(block) => fmt_block(f, block),
        }
    }
}

impl fmt::Display for Expression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expression::Identifier(ident) => write!(f, "{ident}"),
            Expression::IntegerLiteral(val) => write!(f, "{val}"),
            Expression::Prefix { operator, right } => {
                write!(f, "({operator}{right})")
            }
            Expression::Infix {
                left,
                operator,
                right,
            } => {
                write!(f, "({left} {operator} {right})")
            }
            Expression::Boolean(val) => write!(f, "{val}"),
            Expression::If {
                condition,
                consequence,
                alternative,
            } => {
                write!(f, "if {condition} ")?;
                fmt_block(f, consequence)?;
                if let Some(alt) = alternative {
                    write!(f, " else ")?;
                    fmt_block(f, alt)?;
                }
                Ok(())
            }
            Expression::FunctionLiteral { parameters, body } => {
                let params = parameters.join(", ");
                write!(f, "fn({params}) ")?;
                fmt_block(f, body)
            }
            Expression::Call {
                function,
                arguments,
            } => {
                let args = arguments
                    .iter()
                    .map(|arg| arg.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "{function}({args})")
            }
        }
    }
}

impl fmt::Display for PrefixOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let op = match self {
            PrefixOperator::Bang => "!",
            PrefixOperator::Minus => "-",
        };
        write!(f, "{op}")
    }
}

impl fmt::Display for InfixOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let op = match self {
            InfixOperator::Plus => "+",
            InfixOperator::Minus => "-",
            InfixOperator::Asterisk => "*",
            InfixOperator::Slash => "/",
            InfixOperator::Lt => "<",
            InfixOperator::Gt => ">",
            InfixOperator::Eq => "==",
            InfixOperator::NotEq => "!=",
        };
        write!(f, "{op}")
    }
}
