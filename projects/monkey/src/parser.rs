use crate::{Block, Expression, InfixOperator, Lexer, PrefixOperator, Program, Statement, Token};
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
        prefix.insert(discriminant(&Token::If), Parser::parse_if_expression);
        prefix.insert(
            discriminant(&Token::Function),
            Parser::parse_function_literal,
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
        infix.insert(discriminant(&Token::Lparen), Parser::parse_call_expression);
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

        let value = self.parse_expression(Precedence::Lowest);

        while !self.curr_token_is(Token::Semicolon) {
            self.next_token();
        }

        let statement = Statement::Return { value };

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

        self.next_token();

        let value = self.parse_expression(Precedence::Lowest);

        while !self.curr_token_is(Token::Semicolon) {
            self.next_token();
        }

        let statement = Statement::Let { name, value };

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

    pub fn parse_if_expression(&mut self) -> Option<Expression> {
        if !self.expect_peek(Token::Lparen) {
            return None;
        }
        self.next_token();

        let condition = self.parse_expression(Precedence::Lowest)?;

        if !self.expect_peek(Token::Rparen) {
            return None;
        }

        if !self.expect_peek(Token::Lbrace) {
            return None;
        }

        let consequence = self.parse_block_statement();

        let alternative = if self.peek_token_is(Token::Else) {
            self.next_token();

            if !self.expect_peek(Token::Lbrace) {
                return None;
            }

            Some(self.parse_block_statement())
        } else {
            None
        };
        let expression = Expression::If {
            condition: Box::new(condition),
            consequence,
            alternative,
        };
        Some(expression)
    }

    pub fn parse_block_statement(&mut self) -> Block {
        let mut statements: Vec<Statement> = Vec::new();

        self.next_token();

        while !self.curr_token_is(Token::Rbrace) && !self.curr_token_is(Token::Eof) {
            if let Some(statement) = self.parse_statement() {
                statements.push(statement);
            }

            self.next_token();
        }

        statements
    }

    pub fn parse_function_literal(&mut self) -> Option<Expression> {
        if !self.expect_peek(Token::Lparen) {
            return None;
        }

        let parameters = self.parse_function_parameters();

        if !self.expect_peek(Token::Lbrace) {
            return None;
        }

        let body = self.parse_block_statement();

        Some(Expression::FunctionLiteral { parameters, body })
    }

    pub fn parse_function_parameters(&mut self) -> Vec<String> {
        let mut identifiers: Vec<String> = Vec::new();

        if self.peek_token_is(Token::Rparen) {
            self.next_token();
            return identifiers;
        }

        self.next_token();

        identifiers.push(self.curr.to_string());

        while self.peek_token_is(Token::Comma) {
            self.next_token();
            self.next_token();
            identifiers.push(self.curr.to_string());
        }

        if !self.expect_peek(Token::Rparen) {
            return vec![];
        }

        identifiers
    }

    pub fn parse_call_expression(&mut self, function: Expression) -> Option<Expression> {
        let arguments = self.parse_call_arguments()?;
        let exp = Expression::Call {
            function: Box::new(function),
            arguments,
        };
        Some(exp)
    }

    pub fn parse_call_arguments(&mut self) -> Option<Vec<Expression>> {
        let mut args: Vec<Expression> = Vec::new();

        if self.peek_token_is(Token::Rparen) {
            self.next_token();
            return Some(args);
        }

        self.next_token();

        args.push(self.parse_expression(Precedence::Lowest)?);
        while self.peek_token_is(Token::Comma) {
            self.next_token();
            self.next_token();

            args.push(self.parse_expression(Precedence::Lowest)?);
        }
        if !self.expect_peek(Token::Rparen) {
            return Some(vec![]);
        }

        Some(args)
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

    pub fn errors(&self) -> &[String] {
        &self.errors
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
        Token::Lparen => Precedence::Call,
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
            Statement::Let { name, .. } => assert_eq!(name, expected_name, "wrong let name"),
            _ => panic!("expected a let statement for {expected_name}"),
        }
    }

    fn assert_return(stmt: &Statement) {
        assert!(
            matches!(stmt, Statement::Return { .. }),
            "expected a return statement"
        );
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

    // Port of TestLetStatements (updated version).
    #[test]
    fn let_statements() {
        let cases = [
            ("let x = 5;", "x", int(5)),
            ("let y = true;", "y", Expression::Boolean(true)),
            ("let foobar = y;", "foobar", ident("y")),
        ];
        for (input, name, value) in cases {
            let (program, errors) = parse(input);
            assert_no_errors(&errors);
            assert_eq!(
                program.statements.len(),
                1,
                "{input}: wrong number of statements"
            );
            assert_eq!(
                program.statements[0],
                Statement::Let {
                    name: name.to_string(),
                    value: Some(value),
                },
                "{input}"
            );
        }
    }

    // Port of TestReturnStatements (updated version).
    #[test]
    fn return_statements() {
        let cases = [
            ("return 5;", int(5)),
            ("return true;", Expression::Boolean(true)),
            ("return foobar;", ident("foobar")),
        ];
        for (input, value) in cases {
            let (program, errors) = parse(input);
            assert_no_errors(&errors);
            assert_eq!(
                program.statements.len(),
                1,
                "{input}: wrong number of statements"
            );
            assert_eq!(
                program.statements[0],
                Statement::Return { value: Some(value) },
                "{input}"
            );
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
            ("a + add(b * c) + d", "((a + add((b * c))) + d)"),
            (
                "add(a, b, 1, 2 * 3, 4 + 5, add(6, 7 * 8))",
                "add(a, b, 1, (2 * 3), (4 + 5), add(6, (7 * 8)))",
            ),
            (
                "add(a + b + c * d / f + g)",
                "add((((a + b) + ((c * d) / f)) + g))",
            ),
        ];
        for (input, expected) in cases {
            let (program, errors) = parse(input);
            assert_no_errors(&errors);
            assert_eq!(program.to_string(), expected, "input: {input}");
        }
    }

    // ---------- paste into `mod tests` in parser.rs ----------

    // Helper: builds an if expression. Put it with the other helpers.
    fn if_expr(
        condition: Expression,
        consequence: Vec<Statement>,
        alternative: Option<Vec<Statement>>,
    ) -> Expression {
        Expression::If {
            condition: Box::new(condition),
            consequence,
            alternative,
        }
    }

    // ---------- 2.8: if expressions ----------

    // Port of TestIfExpression.
    #[test]
    fn if_expression() {
        let (program, errors) = parse("if (x < y) { x }");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");
        assert_eq!(
            program.statements[0],
            expr_statement(if_expr(
                infix(ident("x"), InfixOperator::Lt, ident("y")),
                vec![expr_statement(ident("x"))],
                None,
            ))
        );
    }

    // Port of TestIfElseExpression.
    #[test]
    fn if_else_expression() {
        let (program, errors) = parse("if (x < y) { x } else { y }");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");
        assert_eq!(
            program.statements[0],
            expr_statement(if_expr(
                infix(ident("x"), InfixOperator::Lt, ident("y")),
                vec![expr_statement(ident("x"))],
                Some(vec![expr_statement(ident("y"))]),
            ))
        );
    }

    // Not in the book: a block can hold several statements of any kind.
    #[test]
    fn if_block_with_multiple_statements() {
        let (program, errors) = parse("if (x) { let a = 5; return a; a }");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");

        let Statement::Expression {
            expression: Some(Expression::If { consequence, .. }),
        } = &program.statements[0]
        else {
            panic!("expected an if expression statement");
        };
        assert_eq!(consequence.len(), 3, "wrong number of block statements");
        assert_let(&consequence[0], "a");
        assert_return(&consequence[1]);
        assert_eq!(consequence[2], expr_statement(ident("a")));
    }

    // Not in the book: an empty block is valid and gives an empty consequence.
    #[test]
    fn if_empty_blocks() {
        let (program, errors) = parse("if (x) {} else {}");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");
        assert_eq!(
            program.statements[0],
            expr_statement(if_expr(ident("x"), vec![], Some(vec![])))
        );
    }

    // Not in the book: the condition goes through normal precedence parsing.
    #[test]
    fn if_complex_condition() {
        let (program, errors) = parse("if (a + b * c > d) { x }");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");
        assert_eq!(
            program.statements[0],
            expr_statement(if_expr(
                infix(
                    infix(
                        ident("a"),
                        InfixOperator::Plus,
                        infix(ident("b"), InfixOperator::Asterisk, ident("c")),
                    ),
                    InfixOperator::Gt,
                    ident("d"),
                ),
                vec![expr_statement(ident("x"))],
                None,
            ))
        );
    }

    // Not in the book: ifs nest inside blocks.
    #[test]
    fn nested_if() {
        let (program, errors) = parse("if (x) { if (y) { z } else { w } }");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");
        assert_eq!(
            program.statements[0],
            expr_statement(if_expr(
                ident("x"),
                vec![expr_statement(if_expr(
                    ident("y"),
                    vec![expr_statement(ident("z"))],
                    Some(vec![expr_statement(ident("w"))]),
                ))],
                None,
            ))
        );
    }

    // Not in the book: parsing picks up correctly after an if, with or without `;`.
    #[test]
    fn statements_after_if() {
        let cases = ["if (x) { y } z", "if (x) { y }; z"];
        for input in cases {
            let (program, errors) = parse(input);
            assert_no_errors(&errors);
            assert_eq!(
                program.statements.len(),
                2,
                "{input}: wrong number of statements"
            );
            assert_eq!(
                program.statements[0],
                expr_statement(if_expr(ident("x"), vec![expr_statement(ident("y"))], None)),
                "{input}"
            );
            assert_eq!(program.statements[1], expr_statement(ident("z")), "{input}");
        }
    }

    // Not in the book: the `}` closing a block must not end the outer program.
    #[test]
    fn if_else_then_more_statements() {
        let (program, errors) = parse("if (x) { a } else { b } let c = 1;");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 2, "wrong number of statements");
        assert_let(&program.statements[1], "c");
    }

    // Not in the book: each missing piece of syntax gives exactly one
    // "expected next token" error. Leftover tokens may add other errors.
    #[test]
    fn if_syntax_errors() {
        let cases = [
            "if x { y }",          // missing (
            "if (x { y }",         // missing )
            "if (x) y",            // missing { after condition
            "if (x) { y } else z", // missing { after else
        ];
        for input in cases {
            let (_program, errors) = parse(input);
            assert_eq!(
                count_peek_errors(&errors),
                1,
                "{input}: wrong number of peek errors:\n{}",
                errors.join("\n")
            );
        }
    }

    // Display check. Matches the fmt_block Display (no braces printed).
    #[test]
    fn if_display() {
        let cases = [
            ("if (x < y) { x }", "if (x < y) x"),
            ("if (x < y) { x } else { y }", "if (x < y) x else y"),
            ("if (x) { a + b * c }", "if x (a + (b * c))"),
        ];
        for (input, expected) in cases {
            let (program, errors) = parse(input);
            assert_no_errors(&errors);
            assert_eq!(program.to_string(), expected, "input: {input}");
        }
    }

    // Port of TestFunctionLiteralParsing.
    #[test]
    fn function_literal_parsing() {
        let (program, errors) = parse("fn(x, y) { x + y; }");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");
        assert_eq!(
            program.statements[0],
            expr_statement(Expression::FunctionLiteral {
                parameters: vec!["x".to_string(), "y".to_string()],
                body: vec![expr_statement(infix(
                    ident("x"),
                    InfixOperator::Plus,
                    ident("y")
                ))],
            })
        );
    }

    // Port of TestFunctionParameterParsing.
    #[test]
    fn function_parameter_parsing() {
        let cases: [(&str, &[&str]); 3] = [
            ("fn() {};", &[]),
            ("fn(x) {};", &["x"]),
            ("fn(x, y, z) {};", &["x", "y", "z"]),
        ];
        for (input, expected_params) in cases {
            let (program, errors) = parse(input);
            assert_no_errors(&errors);

            let Statement::Expression {
                expression: Some(Expression::FunctionLiteral { parameters, .. }),
            } = &program.statements[0]
            else {
                panic!("{input}: expected a function literal statement");
            };

            assert_eq!(parameters, expected_params, "{input}");
        }
    }

    // Port of TestCallExpressionParsing.
    #[test]
    fn call_expression_parsing() {
        let (program, errors) = parse("add(1, 2 * 3, 4 + 5);");
        assert_no_errors(&errors);
        assert_eq!(program.statements.len(), 1, "wrong number of statements");
        assert_eq!(
            program.statements[0],
            expr_statement(Expression::Call {
                function: Box::new(ident("add")),
                arguments: vec![
                    int(1),
                    infix(int(2), InfixOperator::Asterisk, int(3)),
                    infix(int(4), InfixOperator::Plus, int(5)),
                ],
            })
        );
    }
}
