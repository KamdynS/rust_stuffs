use crate::token::Token;

pub struct Lexer<'a> {
    input: &'a str,
    position: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self { input, position: 0 }
    }

    fn peek(&self) -> Option<u8> {
        self.input.as_bytes().get(self.position).copied()
    }

    pub fn next_token(&mut self) -> Token {
        let Some(c) = self.peek() else {
            return Token::Eof;
        };

        self.position += 1;
        match c {
            b'=' => Token::Assign,
            b';' => Token::Semicolon,
            b'(' => Token::Lparen,
            b')' => Token::Rparen,
            b',' => Token::Comma,
            b'+' => Token::Plus,
            b'{' => Token::Lbrace,
            b'}' => Token::Rbrace,
            _ => Token::Eof,
        }
    }
}

impl Iterator for Lexer<'_> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        match self.next_token() {
            Token::Eof => None,
            tok => Some(tok),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Port of TestNextToken from section 1.3 of the book. The book checks
    // type and literal separately; here the variant carries both.
    #[test]
    fn next_token_single_char_tokens() {
        let input = "=+(){},;";
        let expected = [
            Token::Assign,
            Token::Plus,
            Token::Lparen,
            Token::Rparen,
            Token::Lbrace,
            Token::Rbrace,
            Token::Comma,
            Token::Semicolon,
            Token::Eof,
        ];

        let mut lexer = Lexer::new(input);
        for (i, want) in expected.into_iter().enumerate() {
            assert_eq!(lexer.next_token(), want, "tests[{i}] - wrong token");
        }
    }

    fn ident(name: &str) -> Token {
        Token::Ident(name.to_string())
    }

    fn int(literal: &str) -> Token {
        Token::Int(literal.to_string())
    }

    // Port of the extended TestNextToken from section 1.3.
    #[test]
    fn next_token_monkey_source() {
        let input = "let five = 5;
let ten = 10;

let add = fn(x, y) {
  x + y;
};

let result = add(five, ten);
";
        let expected = [
            Token::Let,
            ident("five"),
            Token::Assign,
            int("5"),
            Token::Semicolon,
            Token::Let,
            ident("ten"),
            Token::Assign,
            int("10"),
            Token::Semicolon,
            Token::Let,
            ident("add"),
            Token::Assign,
            Token::Function,
            Token::Lparen,
            ident("x"),
            Token::Comma,
            ident("y"),
            Token::Rparen,
            Token::Lbrace,
            ident("x"),
            Token::Plus,
            ident("y"),
            Token::Semicolon,
            Token::Rbrace,
            Token::Semicolon,
            Token::Let,
            ident("result"),
            Token::Assign,
            ident("add"),
            Token::Lparen,
            ident("five"),
            Token::Comma,
            ident("ten"),
            Token::Rparen,
            Token::Semicolon,
            Token::Eof,
        ];

        let mut lexer = Lexer::new(input);
        for (i, want) in expected.into_iter().enumerate() {
            assert_eq!(lexer.next_token(), want, "tests[{i}] - wrong token");
        }
    }

    // Same input through the Iterator adapter: Eof becomes the end of iteration.
    #[test]
    fn iterator_single_char_tokens() {
        let tokens: Vec<Token> = Lexer::new("=+(){},;").collect();
        assert_eq!(
            tokens,
            vec![
                Token::Assign,
                Token::Plus,
                Token::Lparen,
                Token::Rparen,
                Token::Lbrace,
                Token::Rbrace,
                Token::Comma,
                Token::Semicolon,
            ]
        );
    }
}
