use crate::{Expression, InfixOperator, Lexer, PrefixOperator, Program, Statement, Token};
use std::collections::HashMap;
use std::mem::{Discriminant, discriminant};

type PrefixParseFn<'a> = fn(&mut Parser<'a>) -> Option<Expression>;
type InfixParseFn<'a> = fn(&mut Parser<'a>, Expression) -> Option<Expression>;

pub struct Parser<'a> {
    curr: Token,
    peek: Token,
    lexer: Lexer<'a>,
    errors: Vec<String>,
    prefix_parse_fns: HashMap<Discriminant<Token>, PrefixParseFn<'a>>,
    infix_parse_fns: HashMap<Discriminant<Token>, InfixParseFn<'a>>,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut lexer = Lexer::new(input);
        let curr_temp = lexer.next_token();
        let peek_temp = lexer.next_token();
        let mut prefix: HashMap<Discriminant<Token>, PrefixParseFn<'a>> = HashMap::new();
        prefix.insert(
            discriminant(&Token::Ident("".to_string())),
            Parser::parse_identifier,
        );
        prefix.insert(
            discriminant(&Token::Int("".to_string())),
            Parser::parse_integer_literal,
        );
        prefix.insert(discriminant(&Token::Bang), Parser::parse_prefix_expression);
        prefix.insert(discriminant(&Token::Minus), Parser::parse_prefix_expression);
        prefix.insert(discriminant(&Token::True), Parser::parse_boolean);
        prefix.insert(discriminant(&Token::False), Parser::parse_boolean);
        prefix.insert(
            discriminant(&Token::Lparen),
            Parser::parse_grouped_expression,
        );
        let mut infix: HashMap<Discriminant<Token>, InfixParseFn<'a>> = HashMap::new();
        infix.insert(discriminant(&Token::Plus), Parser::parse_infix_expression);
        infix.insert(discriminant(&Token::Minus), Parser::parse_infix_expression);
        infix.insert(discriminant(&Token::Slash), Parser::parse_infix_expression);
        infix.insert(
            discriminant(&Token::Asterisk),
            Parser::parse_infix_expression,
        );
        infix.insert(discriminant(&Token::Eq), Parser::parse_infix_expression);
        infix.insert(discriminant(&Token::NotEq), Parser::parse_infix_expression);
        infix.insert(discriminant(&Token::Lt), Parser::parse_infix_expression);
        infix.insert(discriminant(&Token::Gt), Parser::parse_infix_expression);
        Self {
            curr: curr_temp,
            peek: peek_temp,
            lexer,
            errors: Vec::new(),
            prefix_parse_fns: prefix,
            infix_parse_fns: infix,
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
            Token::Return => self.parse_return_statement(),
            Token::Let => self.parse_let_statement(),
            _ => self.parse_expression_statement(),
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

    pub fn parse_expression_statement(&mut self) -> Option<Statement> {
        let statement_expression = self.parse_expression(Precedence::Lowest)?;

        let statement = Statement::Expression {
            expression: Some(statement_expression),
        };

        if self.peek_token_is(Token::Semicolon) {
            self.next_token();
        }

        Some(statement)
    }

    pub fn parse_expression(&mut self, prec: Precedence) -> Option<Expression> {
        let prefix = match self.prefix_parse_fns.get(&discriminant(&self.curr)) {
            Some(&val) => val,
            None => {
                self.no_prefix_parse_fn_error(self.curr.to_string());
                return None;
            }
        };
        let mut left_exp = prefix(self)?;
        while !self.peek_token_is(Token::Semicolon) && (prec < check_precedence(&self.peek)) {
            let infix = match self.infix_parse_fns.get(&discriminant(&self.peek)) {
                Some(&val) => val,
                None => break,
            };

            self.next_token();
            left_exp = infix(self, left_exp)?;
        }

        Some(left_exp)
    }

    pub fn parse_prefix_expression(&mut self) -> Option<Expression> {
        let operator = PrefixOperator::try_from(&self.curr);
        self.next_token();
        let right = self.parse_expression(Precedence::Prefix)?;
        Some(Expression::Prefix {
            operator: operator.ok()?,

            right: Box::new(right),
        })
    }

    pub fn parse_identifier(&mut self) -> Option<Expression> {
        let Token::Ident(text) = &self.curr else {
            return None;
        };

        Some(Expression::Identifier(text.to_string()))
    }

    pub fn parse_integer_literal(&mut self) -> Option<Expression> {
        let Token::Int(num) = &self.curr else {
            return None;
        };

        match num.parse::<i64>() {
            Ok(parsed_num) => Some(Expression::IntegerLiteral(parsed_num)),
            Err(_e) => {
                let error = format!("could not parse {num} as integer");
                self.errors.push(error);
                None
            }
        }
    }

    pub fn parse_infix_expression(&mut self, left: Expression) -> Option<Expression> {
        let operator = InfixOperator::try_from(&self.curr).ok()?;
        let precedence = check_precedence(&self.curr);
        self.next_token();
        let right = self.parse_expression(precedence)?;
        let result = Expression::Infix {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        };
        Some(result)
    }

    pub fn parse_boolean(&mut self) -> Option<Expression> {
        let bool = self.curr_token_is(Token::True);
        Some(Expression::Boolean(bool))
    }

    pub fn parse_grouped_expression(&mut self) -> Option<Expression> {
        self.next_token();

        let exp = self.parse_expression(Precedence::Lowest)?;

        if !self.expect_peek(Token::Rparen) {
            return None;
        }

        Some(exp)
    }

    pub fn no_prefix_parse_fn_error(&mut self, token: String) {
        let msg = format!("no prefix parse function for {token:?} found");
        self.errors.push(msg);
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

#[derive(PartialEq, PartialOrd, Debug, Clone, Copy)]
pub enum Precedence {
    Lowest,
    Equals,      // ==
    LessGreater, // > or <
    Sum,         // +
    Product,     // *
    Prefix,      // -x or !x
    Call,        // my_function(x)
}

pub fn check_precedence(t: &Token) -> Precedence {
    match t {
        Token::Eq | Token::NotEq => Precedence::Equals,
        Token::Lt | Token::Gt => Precedence::LessGreater,
        Token::Plus | Token::Minus => Precedence::Sum,
        Token::Slash | Token::Asterisk => Precedence::Product,
        _ => Precedence::Lowest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---------- helpers ----------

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

    // Counts only errors from peek_errors ("expected next token ..."),
    // ignoring extra errors from leftover pieces of broken statements.
    fn count_peek_errors(errors: &[String]) -> usize {
        errors
            .iter()
            .filter(|e| e.starts_with("expected next token"))
            .count()
    }

    fn assert_let(stmt: &Statement, expected_name: &str) {
        match stmt {
            Statement::Let { name, value } => {
                assert_eq!(name, expected_name, "wrong let name");
                // Values are still skipped. Delete this once they're parsed.
                assert!(
                    value.is_none(),
                    "let {expected_name}: value should be empty for now"
                );
            }
            _ => panic!("expected a let statement for {expected_name}"),
        }
    }

    fn assert_return(stmt: &Statement) {
        match stmt {
            Statement::Return { value } => {
                // Values are still skipped. Delete this once they're parsed.
                assert!(value.is_none(), "return value should be empty for now");
            }
            _ => panic!("expected a return statement"),
        }
    }

    fn expr_statement(expression: Expression) -> Statement {
        Statement::Expression {
            expression: Some(expression),
        }
    }

    fn ident(name: &str) -> Expression {
        Expression::Identifier(name.to_string())
    }

    fn int(value: i64) -> Expression {
        Expression::IntegerLiteral(value)
    }

    fn prefix(operator: PrefixOperator, right: Expression) -> Expression {
        Expression::Prefix {
            operator,
            right: Box::new(right),
        }
    }

    fn infix(left: Expression, operator: InfixOperator, right: Expression) -> Expression {
        Expression::Infix {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        }
    }

    // ---------- 2.4: let statements ----------

    // Port of TestLetStatements.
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

    // The broken-input version from 2.4. Counts only the let errors:
    // leftover pieces of a broken let may produce extra errors or
    // statements of their own (e.g. the `=` in `let = 10;`).
    #[test]
    fn let_statement_errors() {
        let input = "
let x 5;
let = 10;
let 838383;
";
        let (_program, errors) = parse(input);
        assert_eq!(
            count_peek_errors(&errors),
            3,
            "wrong number of let errors:\n{}",
            errors.join("\n")
        );
    }

    // Not in the book: a bad statement must not swallow the good one after it.
    #[test]
    fn recovers_after_error() {
        let (program, errors) = parse("let = 5; let y = 10;");
        assert_eq!(
            count_peek_errors(&errors),
            1,
            "wrong number of let errors:\n{}",
            errors.join("\n")
        );
        let last = program.statements.last().expect("no statements at all");
        assert_let(last, "y");
    }

    // Not in the book: the loop must stop cleanly at EOF.
    #[test]
    fn empty_input() {
        let (program, errors) = parse("");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 0);
    }

    // ---------- 2.5: return statements ----------

    // Port of TestReturnStatements.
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

    // Not in the book: statements go to the right function, order is kept.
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

    // ---------- 2.6: identifiers ----------

    // Port of TestIdentifierExpression.
    #[test]
    fn identifier_expression() {
        let (program, errors) = parse("foobar;");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");
        assert_eq!(program.statements[0], expr_statement(ident("foobar")));
    }

    // Not in the book: the semicolon after an expression statement is optional.
    #[test]
    fn identifier_without_semicolon() {
        let (program, errors) = parse("foobar");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");
        assert_eq!(program.statements[0], expr_statement(ident("foobar")));
    }

    // Not in the book: expression statements mix with lets, order is kept.
    #[test]
    fn identifiers_mixed_with_let() {
        let input = "
let x = 5;
x;
y
";
        let (program, errors) = parse(input);
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 3, "wrong number of statements");

        assert_let(&program.statements[0], "x");
        assert_eq!(program.statements[1], expr_statement(ident("x")));
        assert_eq!(program.statements[2], expr_statement(ident("y")));
    }

    // ---------- 2.6: integer literals ----------

    // Port of TestIntegerLiteralExpression.
    #[test]
    fn integer_literal_expression() {
        let (program, errors) = parse("5;");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");
        assert_eq!(program.statements[0], expr_statement(int(5)));
    }

    // Not in the book: the largest i64 still fits.
    #[test]
    fn integer_literal_max() {
        let (program, errors) = parse("9223372036854775807;");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");
        assert_eq!(program.statements[0], expr_statement(int(i64::MAX)));
    }

    // Not in the book: a literal too big for i64 records one error.
    // No semicolon on purpose: a stray `;` would add a no-prefix error.
    #[test]
    fn integer_literal_overflow() {
        let (program, errors) = parse("99999999999999999999");
        assert_eq!(
            errors.len(),
            1,
            "wrong number of errors:\n{}",
            errors.join("\n")
        );
        assert_eq!(
            program.statements.len(),
            0,
            "a failed literal should not become a statement"
        );
    }

    // ---------- 2.6: prefix operators ----------

    // Port of TestParsingPrefixExpressions.
    #[test]
    fn prefix_expressions() {
        let cases = [
            ("!5;", prefix(PrefixOperator::Bang, int(5))),
            ("-15;", prefix(PrefixOperator::Minus, int(15))),
        ];
        for (input, expected) in cases {
            let (program, errors) = parse(input);
            assert_no_errors(&errors);
            assert_eq!(
                program.statements.len(),
                1,
                "{input}: wrong number of statements"
            );
            assert_eq!(program.statements[0], expr_statement(expected), "{input}");
        }
    }

    // Not in the book: the operand can be any expression, not just an integer.
    #[test]
    fn prefix_on_identifier() {
        let (program, errors) = parse("-foobar;");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");
        assert_eq!(
            program.statements[0],
            expr_statement(prefix(PrefixOperator::Minus, ident("foobar")))
        );
    }

    // Not in the book: prefix operators nest. `!-5` is bang applied to (minus 5).
    #[test]
    fn nested_prefix() {
        let (program, errors) = parse("!-5;");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");
        assert_eq!(
            program.statements[0],
            expr_statement(prefix(
                PrefixOperator::Bang,
                prefix(PrefixOperator::Minus, int(5))
            ))
        );
    }

    // Not in the book: a token with no prefix parse function records an error.
    #[test]
    fn no_prefix_parse_fn_error() {
        let (_program, errors) = parse("+5");
        assert_eq!(
            errors.len(),
            1,
            "wrong number of errors:\n{}",
            errors.join("\n")
        );
    }

    // Not in the book: a prefix operator with nothing after it fails cleanly.
    #[test]
    fn prefix_missing_operand() {
        let (program, errors) = parse("-;");
        assert_eq!(
            errors.len(),
            1,
            "wrong number of errors:\n{}",
            errors.join("\n")
        );
        assert_eq!(
            program.statements.len(),
            0,
            "a failed prefix should not become a statement"
        );
    }

    // ---------- 2.8: infix operators ----------

    // Port of TestParsingInfixExpressions.
    #[test]
    fn infix_expressions() {
        let cases = [
            ("5 + 5;", InfixOperator::Plus),
            ("5 - 5;", InfixOperator::Minus),
            ("5 * 5;", InfixOperator::Asterisk),
            ("5 / 5;", InfixOperator::Slash),
            ("5 > 5;", InfixOperator::Gt),
            ("5 < 5;", InfixOperator::Lt),
            ("5 == 5;", InfixOperator::Eq),
            ("5 != 5;", InfixOperator::NotEq),
        ];
        for (input, operator) in cases {
            let (program, errors) = parse(input);
            assert_no_errors(&errors);
            assert_eq!(
                program.statements.len(),
                1,
                "{input}: wrong number of statements"
            );
            assert_eq!(
                program.statements[0],
                expr_statement(infix(int(5), operator, int(5))),
                "{input}"
            );
        }
    }

    // Not in the book: an infix operator with nothing after it fails cleanly
    // and doesn't keep a half-built expression.
    #[test]
    fn infix_missing_right_operand() {
        let (program, errors) = parse("5 +");
        assert_eq!(
            errors.len(),
            1,
            "wrong number of errors:\n{}",
            errors.join("\n")
        );
        assert_eq!(
            program.statements.len(),
            0,
            "a failed infix should not become a statement"
        );
    }

    // Port of TestOperatorPrecedenceParsing. Compares the program's Display
    // output, so this also tests the AST's Display impls.
    #[test]
    fn operator_precedence() {
        let cases = [
            ("-a * b", "((-a) * b)"),
            ("!-a", "(!(-a))"),
            ("a + b + c", "((a + b) + c)"),
            ("a + b - c", "((a + b) - c)"),
            ("a * b * c", "((a * b) * c)"),
            ("a * b / c", "((a * b) / c)"),
            ("a + b / c", "(a + (b / c))"),
            ("a + b * c + d / e - f", "(((a + (b * c)) + (d / e)) - f)"),
            ("3 + 4; -5 * 5", "(3 + 4)((-5) * 5)"),
            ("5 > 4 == 3 < 4", "((5 > 4) == (3 < 4))"),
            ("5 < 4 != 3 > 4", "((5 < 4) != (3 > 4))"),
            (
                "3 + 4 * 5 == 3 * 1 + 4 * 5",
                "((3 + (4 * 5)) == ((3 * 1) + (4 * 5)))",
            ),
        ];
        for (input, expected) in cases {
            let (program, errors) = parse(input);
            assert_no_errors(&errors);
            assert_eq!(program.to_string(), expected, "input: {input}");
        }
    }
}
