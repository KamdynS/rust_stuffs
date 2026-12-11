#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Illegal(char),
    Eof,
    Ident(String),
    Int(String),
    Assign,
    Plus,
    Comma,
    Semicolon,
    Lparen,
    Rparen,
    Lbrace,
    Rbrace,
    Function,
    Let,
}
