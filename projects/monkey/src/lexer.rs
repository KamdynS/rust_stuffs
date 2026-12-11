use crate::token::Token;

pub fn is_letter(bytes: u8) -> bool {
    bytes.is_ascii_alphabetic() || bytes == b'_'
}

pub fn lookup_identifier(ident: &str) -> Token {
    match ident {
        "fn" => Token::Function,
        "let" => Token::Let,
        "true" => Token::True,
        "false" => Token::False,
        "if" => Token::If,
        "else" => Token::Else,
        "return" => Token::Return,
        _ => Token::Ident(ident.to_string()),
    }
}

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

    /// We advance while the predicate is true
    /// using a predicate allows us to pass nice closures for our stop conditions
    /// we return the consumed slice
    fn read_while(&mut self, pred: impl Fn(u8) -> bool) -> &'a str {
        let start = self.position;
        // Keep going if we have bytes and they satisfy our closure
        while matches!(self.peek(), Some(b) if pred(b)) {
            self.position += 1;
        }
        &self.input[start..self.position]
    }

    fn eat(&mut self, expected: u8) -> bool {
        if self.peek() == Some(expected) {
            self.position += 1;
            true
        } else {
            false
        }
    }

    pub fn next_token(&mut self) -> Token {
        // Skip whitespace
        self.read_while(|b| b.is_ascii_whitespace());

        let Some(b) = self.peek() else {
            return Token::Eof;
        };

        if is_letter(b) {
            return lookup_identifier(self.read_while(is_letter));
        }

        if b.is_ascii_digit() {
            return Token::Int(self.read_while(|b| b.is_ascii_digit()).to_string());
        }

        self.position += 1;
        match b {
            b'=' => {
                if self.eat(b'=') {
                    Token::Eq
                } else {
                    Token::Assign
                }
            }
            b'!' => {
                if self.eat(b'=') {
                    Token::NotEq
                } else {
                    Token::Bang
                }
            }
            b';' => Token::Semicolon,
            b'(' => Token::Lparen,
            b')' => Token::Rparen,
            b',' => Token::Comma,
            b'+' => Token::Plus,
            b'{' => Token::Lbrace,
            b'}' => Token::Rbrace,
            b'-' => Token::Minus,
            b'/' => Token::Slash,
            b'*' => Token::Asterisk,
            b'<' => Token::Lt,
            b'>' => Token::Gt,
            _ => {
                let c = self.input[self.position - 1..].chars().next().unwrap();
                self.position += c.len_utf8() - 1;
                Token::Illegal(c)
            }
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
