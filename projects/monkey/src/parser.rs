use crate::Lexer;
use crate::Token;

pub struct Parser<'a> {
    curr: Token,
    peek: Token,
    lexer: Lexer<'a>,
    errors: Vec<String>,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            curr: ,
            peek: ,
            lexer: Lexer::new(input),
            errors: Vec::new(),
        }
    }

    pub fn parse_program() -> bool {
        todo!()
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
        let mut parser = Parser::new(Lexer::new(input));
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
}
