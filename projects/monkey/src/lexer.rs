use crate::token::Token;
use std::char;

struct Lexer {
    input: String,
    position: i32,
    read_position: i32,
    char: char,
}

impl Lexer for Lexer {
    fn new(input: String) -> Self {
        Lexer {
            input,
            position: 0,
            read_position: 0,
            char,
        }
    }
}
