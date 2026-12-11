#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Illegal(char),
    Eof,
    Ident(String),
    Int(String),
    Assign,
    Plus,
    Minus,
    // !
    Bang,
    Eq,
    NotEq,
    Asterisk,
    Slash,
    Comma,
    Semicolon,
    Lparen,
    Rparen,
    Lbrace,
    Rbrace,
    // <
    Lt,
    // >
    Gt,
    Function,
    Let,
    True,
    False,
    If,
    Else,
    Return,
}
