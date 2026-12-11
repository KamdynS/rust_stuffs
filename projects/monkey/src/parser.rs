use crate::lexer::Lexer;

pub struct Parser<'a> {
    whole: &'a str,
    lexer: Lexer<'a>,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            whole: input,
            lexer: Lexer::new(input),
        }
    }
}
