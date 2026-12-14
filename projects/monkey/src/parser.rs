use crate::{Lexer, Program, Statement, Token};

pub struct Parser<'a> {
    curr: Token,
    peek: Token,
    lexer: Lexer<'a>,
    errors: Vec<String>,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut lexer = Lexer::new(input);
        let curr_temp = lexer.next_token();
        let peek_temp = lexer.next_token();
        Self {
            curr: curr_temp,
            peek: peek_temp,
            lexer,
            errors: Vec::new(),
        }
    }

    pub fn parse_program(&mut self) -> Program {
        let mut program = Program::default();
        while self.curr != Token::Eof {
            match self.parse_statement() {
                Some(statement) => program.statements.push(statement),
                None => println!("No statement found"),
            }
            self.next_token();
        }
        program
    }

    pub fn next_token(&mut self) {
        self.curr = self.peek.clone();
        self.peek = self.lexer.next_token()
    }

    pub fn parse_statement(&mut self) -> Option<Statement> {
        match self.curr {
            Token::Return => Some(self.parse_return_statement()?),
            Token::Let => Some(self.parse_let_statement()?),
            _ => None,
        }
    }

    pub fn parse_return_statement(&mut self) -> Option<Statement> {
        self.next_token();

        while !self.curr_token_is(Token::Semicolon) {
            self.next_token();
        }

        let statement = Statement::Return { value: None };

        Some(statement)
    }

    pub fn parse_let_statement(&mut self) -> Option<Statement> {
        if !self.expect_peek_ident() {
            return None;
        }

        let Token::Ident(text) = &self.curr else {
            return None;
        };
        let name = text.clone();

        if !self.expect_peek(Token::Assign) {
            return None;
        }

        while !self.curr_token_is(Token::Semicolon) {
            self.next_token();
        }

        let statement = Statement::Let { name, value: None };

        Some(statement)
    }

    fn curr_token_is(&self, t: Token) -> bool {
        self.curr == t
    }

    fn peek_token_is(&self, t: Token) -> bool {
        self.peek == t
    }

    fn expect_peek(&mut self, t: Token) -> bool {
        if self.peek_token_is(t.clone()) {
            self.next_token();
            true
        } else {
            self.peek_errors(t);
            false
        }
    }

    fn expect_peek_ident(&mut self) -> bool {
        if matches!(self.peek, Token::Ident(_)) {
            self.next_token();
            true
        } else {
            self.peek_errors(self.peek.clone());
            false
        }
    }

    pub fn peek_errors(&mut self, t: Token) {
        let peek = self.peek.clone();
        let message = format!("expected next token to be {t:?}, got {peek:?} instead");
        self.errors.push(message);
    }
}

// Tests for section 2.4 (let statements). Paste at the bottom of parser.rs.
// Assumes: Parser::new(Lexer) -> Parser, and parser.parse_program() -> Program.
// Because this module lives inside parser.rs, it can read the private
// `statements` and `errors` fields directly.

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(input: &str) -> (Program, Vec<String>) {
        let mut parser = Parser::new(input);
        let program = parser.parse_program();
        (program, parser.errors)
    }

    fn assert_no_errors(errors: &[String]) {
        assert!(
            errors.is_empty(),
            "parser had {} errors:\n{}",
            errors.len(),
            errors.join("\n")
        );
    }

    fn assert_let(stmt: &Statement, expected_name: &str) {
        match stmt {
            Statement::Let { name, value } => {
                assert_eq!(name, expected_name, "wrong let name");
                // 2.4 skips expressions. Delete this once values are parsed.
                assert!(
                    value.is_none(),
                    "let {expected_name}: value should be empty in 2.4"
                );
            }
            #[allow(unreachable_patterns)]
            _ => panic!("expected a let statement for {expected_name}"),
        }
    }

    // Port of TestLetStatements from section 2.4.
    #[test]
    fn let_statements() {
        let input = "
let x = 5;
let y = 10;
let foobar = 838383;
";
        let (program, errors) = parse(input);
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 3, "wrong number of statements");

        for (stmt, name) in program.statements.iter().zip(["x", "y", "foobar"]) {
            assert_let(stmt, name);
        }
    }

    // The broken-input version from section 2.4: one error per bad statement.
    #[test]
    fn let_statement_errors() {
        let input = "
let x 5;
let = 10;
let 838383;
";
        let (program, errors) = parse(input);
        assert_eq!(
            errors.len(),
            3,
            "wrong number of errors:\n{}",
            errors.join("\n")
        );
        assert_eq!(
            program.statements.len(),
            0,
            "broken lets should not be kept"
        );
    }

    // Not in the book: a bad statement must not swallow the good one after it.
    #[test]
    fn recovers_after_error() {
        let (program, errors) = parse("let = 5; let y = 10;");
        assert_eq!(
            errors.len(),
            1,
            "wrong number of errors:\n{}",
            errors.join("\n")
        );
        assert_eq!(
            program.statements.len(),
            1,
            "the valid let after the error was lost"
        );
        assert_let(&program.statements[0], "y");
    }

    // Not in the book: the loop must stop cleanly at EOF.
    #[test]
    fn empty_input() {
        let (program, errors) = parse("");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 0);
    }

    // Tests for section 2.5 (return statements).
    // Paste these INSIDE the existing `mod tests { ... }` in parser.rs,
    // below the let-statement tests (they reuse `parse` and `assert_no_errors`).
    // Assumes the new variant is: Statement::Return { value: Option<Expression> }

    fn assert_return(stmt: &Statement) {
        match stmt {
            Statement::Return { value } => {
                // 2.5 still skips expressions. Delete this once values are parsed.
                assert!(value.is_none(), "return value should be empty in 2.5");
            }
            _ => panic!("expected a return statement"),
        }
    }

    // Port of TestReturnStatements from section 2.5.
    #[test]
    fn return_statements() {
        let input = "
return 5;
return 10;
return 993322;
";
        let (program, errors) = parse(input);
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 3, "wrong number of statements");

        for stmt in &program.statements {
            assert_return(stmt);
        }
    }

    // Not in the book: parse_statement sends each statement to the right
    // function, and the order is kept.
    #[test]
    fn mixed_let_and_return() {
        let input = "
let x = 5;
return x;
let y = 10;
";
        let (program, errors) = parse(input);
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 3, "wrong number of statements");

        assert_let(&program.statements[0], "x");
        assert_return(&program.statements[1]);
        assert_let(&program.statements[2], "y");
    }
}
