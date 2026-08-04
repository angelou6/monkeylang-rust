use std::{collections::HashMap, sync::LazyLock, vec};

use crate::{
    lexer::{
        lexer::Lexer,
        token::{Token, TokenType},
    },
    parser::{
        ast::{self, Expression, Statement},
        hash::FakeHash,
    },
};

type PrefixParseFn<'src> = fn(&mut Parser<'src>) -> Option<Expression>;
type InfixParseFn<'src> = fn(&mut Parser<'src>, Expression) -> Option<Expression>;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Precedence {
    Lowest,
    Equals,
    LessGreater,
    Sum,
    Product,
    Prefix,
    Call,
    Index,
}

static PRECEDENCES: LazyLock<HashMap<TokenType, Precedence>> = LazyLock::new(|| {
    HashMap::from([
        (TokenType::Eq, Precedence::Equals),
        (TokenType::NotEq, Precedence::Equals),
        (TokenType::Lt, Precedence::LessGreater),
        (TokenType::Gt, Precedence::LessGreater),
        (TokenType::Plus, Precedence::Sum),
        (TokenType::Minus, Precedence::Sum),
        (TokenType::Slash, Precedence::Product),
        (TokenType::Asterisk, Precedence::Product),
        (TokenType::Lparen, Precedence::Call),
        (TokenType::Lbracket, Precedence::Index),
    ])
});

pub struct Parser<'a> {
    lexer: Lexer<'a>,
    pub errors: Vec<String>,

    cur_token: Token,
    peek_token: Token,

    prefix_parse_fns: HashMap<TokenType, PrefixParseFn<'a>>,
    infix_parse_fns: HashMap<TokenType, InfixParseFn<'a>>,
}

impl<'a> Parser<'a> {
    pub fn new(l: Lexer<'a>) -> Self {
        let mut p = Self {
            lexer: l,
            errors: vec![],
            cur_token: Token::new(TokenType::EOF, "\0"),
            peek_token: Token::new(TokenType::EOF, "\0"),
            prefix_parse_fns: HashMap::new(),
            infix_parse_fns: HashMap::new(),
        };

        p.next_token();
        p.next_token();

        p.register_prefix(TokenType::Ident, Parser::parse_identifier);
        p.register_prefix(TokenType::Int, Parser::parse_integer_literal);
        p.register_prefix(TokenType::Bang, Parser::parse_prefix_expression);
        p.register_prefix(TokenType::Minus, Parser::parse_prefix_expression);
        p.register_prefix(TokenType::True, Parser::parse_boolean);
        p.register_prefix(TokenType::False, Parser::parse_boolean);
        p.register_prefix(TokenType::String, Parser::parse_string_literal);
        p.register_prefix(TokenType::Lparen, Parser::parse_grouped_expression);
        p.register_prefix(TokenType::If, Parser::parse_if_expression);
        p.register_prefix(TokenType::Function, Parser::parse_function_literal);
        p.register_prefix(TokenType::Lbracket, Parser::parse_array_literal);
        p.register_prefix(TokenType::Lbrace, Parser::parse_hash_literal);

        p.register_infix(TokenType::Plus, Parser::parse_infix_expression);
        p.register_infix(TokenType::Minus, Parser::parse_infix_expression);
        p.register_infix(TokenType::Slash, Parser::parse_infix_expression);
        p.register_infix(TokenType::Asterisk, Parser::parse_infix_expression);
        p.register_infix(TokenType::Eq, Parser::parse_infix_expression);
        p.register_infix(TokenType::NotEq, Parser::parse_infix_expression);
        p.register_infix(TokenType::Lt, Parser::parse_infix_expression);
        p.register_infix(TokenType::Gt, Parser::parse_infix_expression);
        p.register_infix(TokenType::Lbracket, Parser::parse_index_expression);
        p.register_infix(TokenType::Lparen, Parser::parse_call_expression);

        p
    }

    fn register_prefix(&mut self, token_type: TokenType, func: PrefixParseFn<'a>) {
        self.prefix_parse_fns.insert(token_type, func);
    }

    fn register_infix(&mut self, token_type: TokenType, func: InfixParseFn<'a>) {
        self.infix_parse_fns.insert(token_type, func);
    }

    fn peek_error(&mut self, tok: &TokenType) {
        self.errors.push(format!(
            "expected next token to be {}, got {} instead",
            tok, self.peek_token.token_type
        ));
    }

    fn peek_precedence(&self) -> Precedence {
        PRECEDENCES
            .get(&self.peek_token.token_type)
            .copied()
            .unwrap_or(Precedence::Lowest)
    }

    fn current_precedence(&self) -> Precedence {
        PRECEDENCES
            .get(&self.cur_token.token_type)
            .copied()
            .unwrap_or(Precedence::Lowest)
    }

    fn next_token(&mut self) {
        self.cur_token = std::mem::replace(&mut self.peek_token, self.lexer.next_token());
    }

    fn current_token_is(&self, tok: TokenType) -> bool {
        self.cur_token.token_type == tok
    }

    fn peek_token_is(&self, tok: &TokenType) -> bool {
        self.peek_token.token_type == *tok
    }

    fn expect_peek(&mut self, tok: TokenType) -> bool {
        if self.peek_token_is(&tok) {
            self.next_token();
            return true;
        }
        self.peek_error(&tok);
        false
    }

    fn parse_prefix_expression(&mut self) -> Option<Expression> {
        let tok = self.cur_token.clone();
        self.next_token();

        Some(Expression::Prefix(ast::PrefixExpression {
            token: tok.clone(),
            operator: tok.literal,
            right: Box::new(self.parse_expression(Precedence::Prefix)),
        }))
    }

    fn parse_index_expression(&mut self, left: ast::Expression) -> Option<Expression> {
        let token = self.cur_token.clone();
        self.next_token();

        let index = self.parse_expression(Precedence::Lowest).unwrap();

        if !self.expect_peek(TokenType::Rbracket) {
            None
        } else {
            Some(Expression::Index(ast::IndexExpression {
                token: token,
                left: Box::new(left),
                index: Box::new(index),
            }))
        }
    }

    fn parse_call_expression(&mut self, function: ast::Expression) -> Option<Expression> {
        Some(Expression::Call(ast::CallExpression {
            token: self.cur_token.clone(),
            function: Box::new(function),
            arguments: self.parse_expression_list(TokenType::Rparen),
        }))
    }

    fn parse_infix_expression(&mut self, left: Expression) -> Option<Expression> {
        let tok = self.cur_token.clone();
        let precedence = self.current_precedence();
        self.next_token();

        Some(Expression::Infix(ast::InfixExpression {
            token: tok.clone(),
            operator: tok.literal,
            left: Box::new(left),
            right: Box::new(self.parse_expression(precedence).unwrap()),
        }))
    }

    fn parse_identifier(&mut self) -> Option<Expression> {
        Some(Expression::Identifier(ast::Identifier {
            token: self.cur_token.clone(),
            value: self.cur_token.literal.clone(),
        }))
    }

    fn parse_let_statement(&mut self) -> Option<Statement> {
        let token = self.cur_token.clone();

        if !self.expect_peek(TokenType::Ident) {
            return None;
        }

        let name = ast::Identifier {
            token: self.cur_token.clone(),
            value: self.cur_token.literal.clone(),
        };

        if !self.expect_peek(TokenType::Assign) {
            return None;
        }

        self.next_token();

        let value = self.parse_expression(Precedence::Lowest);

        while !self.current_token_is(TokenType::Semicolon) && !self.current_token_is(TokenType::EOF)
        {
            self.next_token();
        }

        Some(Statement::Let(ast::LetStatement {
            token: token,
            name: name,
            value: value,
        }))
    }

    fn parse_boolean(&mut self) -> Option<Expression> {
        Some(Expression::Boolean(ast::Boolean {
            token: self.cur_token.clone(),
            value: self.current_token_is(TokenType::True),
        }))
    }

    fn parse_string_literal(&mut self) -> Option<Expression> {
        Some(Expression::String(ast::StringLiteral {
            token: self.cur_token.clone(),
            value: self.cur_token.literal.to_string(),
        }))
    }

    fn parse_grouped_expression(&mut self) -> Option<Expression> {
        self.next_token();
        let exp = self.parse_expression(Precedence::Lowest);

        if !self.expect_peek(TokenType::Rparen) {
            None
        } else {
            exp
        }
    }

    fn parse_block_statement(&mut self) -> ast::BlockStatement {
        let mut block = ast::BlockStatement {
            token: self.cur_token.clone(),
            statements: vec![],
        };

        self.next_token();

        while !self.current_token_is(TokenType::Rbrace) && !self.current_token_is(TokenType::EOF) {
            let stmt = self.parse_statement();
            if let Some(s) = stmt {
                block.statements.push(s);
            }
            self.next_token();
        }

        block
    }

    fn parse_if_expression(&mut self) -> Option<Expression> {
        let tok = self.cur_token.clone();

        if !self.expect_peek(TokenType::Lparen) {
            return None;
        }
        self.next_token();
        let condition = self.parse_expression(Precedence::Lowest);

        if !self.expect_peek(TokenType::Rparen) {
            return None;
        }

        if !self.expect_peek(TokenType::Lbrace) {
            return None;
        }

        let consequence = self.parse_block_statement();
        // 10:29 AM.
        // No he dormido. Mi cerebro se está empezando a apagar.
        let mut alternative: Option<ast::BlockStatement> = None;

        if self.peek_token_is(&TokenType::Else) {
            self.next_token();
            if self.expect_peek(TokenType::Lbrace) {
                alternative = Some(self.parse_block_statement());
            }
        }

        Some(Expression::If(ast::IfExpression {
            token: tok,
            condition: Box::new(condition.unwrap()),
            consequence: consequence,
            alternative: alternative,
        }))
    }

    fn parse_function_parameters(&mut self) -> Vec<ast::Identifier> {
        let mut identifiers = vec![];

        if self.peek_token_is(&TokenType::Rparen) {
            self.next_token();
            return identifiers;
        }

        self.next_token();

        identifiers.push(ast::Identifier {
            token: self.cur_token.clone(),
            value: self.cur_token.literal.clone(),
        });

        while self.peek_token_is(&TokenType::Comma) {
            self.next_token();
            self.next_token();
            identifiers.push(ast::Identifier {
                token: self.cur_token.clone(),
                value: self.cur_token.literal.clone(),
            });
        }

        if !self.expect_peek(TokenType::Rparen) {
            return vec![];
        }

        identifiers
    }

    fn parse_expression_list(&mut self, end: TokenType) -> Vec<ast::Expression> {
        let mut list = vec![];

        if self.peek_token_is(&end) {
            self.next_token();
            return list;
        }

        self.next_token();
        list.push(self.parse_expression(Precedence::Lowest).unwrap());

        while self.peek_token_is(&TokenType::Comma) {
            self.next_token();
            self.next_token();
            list.push(self.parse_expression(Precedence::Lowest).unwrap());
        }

        if !self.expect_peek(end) {
            return vec![];
        }

        list
    }

    fn parse_array_literal(&mut self) -> Option<Expression> {
        Some(Expression::Array(ast::ArrayLiteral {
            token: self.cur_token.clone(),
            elements: self.parse_expression_list(TokenType::Rbracket),
        }))
    }

    fn parse_hash_literal(&mut self) -> Option<Expression> {
        let mut hash = ast::HashLiteral {
            token: self.cur_token.clone(),
            pairs: vec![],
        };

        while !self.peek_token_is(&TokenType::Rbrace) {
            self.next_token();
            let key = self.parse_expression(Precedence::Lowest).unwrap();

            if !self.expect_peek(TokenType::Colon) {
                return None;
            }

            self.next_token();
            let value = self.parse_expression(Precedence::Lowest).unwrap();
            hash.pairs.push(FakeHash::new(key, value));

            if !self.peek_token_is(&TokenType::Rbrace) && !self.expect_peek(TokenType::Comma) {
                return None;
            }
        }

        if !self.expect_peek(TokenType::Rbrace) {
            return None;
        }

        Some(Expression::Hash(hash))
    }

    fn parse_function_literal(&mut self) -> Option<Expression> {
        let tok = self.cur_token.clone();
        if !self.expect_peek(TokenType::Lparen) {
            return None;
        }
        let params = self.parse_function_parameters();

        if !self.expect_peek(TokenType::Lbrace) {
            return None;
        }

        Some(Expression::FunctionLiteral(ast::FunctionLiteral {
            token: tok,
            parameters: params,
            body: Some(self.parse_block_statement()),
        }))
    }

    fn parse_return_statement(&mut self) -> Statement {
        let mut stmt = ast::ReturnStatement {
            token: self.cur_token.clone(),
            return_value: None,
        };

        self.next_token();
        stmt.return_value = self.parse_expression(Precedence::Lowest);
        while !self.current_token_is(TokenType::Semicolon) {
            self.next_token();
        }

        Statement::Return(stmt)
    }

    fn no_prefix_parse_fn_error(&mut self, tok: &TokenType) {
        self.errors
            .push(format!("no prefix parse function for {} found", tok));
    }

    fn parse_expression(&mut self, precedence: Precedence) -> Option<Expression> {
        match self.prefix_parse_fns.get(&self.cur_token.token_type) {
            None => {
                let tt = self.cur_token.token_type.clone();
                self.no_prefix_parse_fn_error(&tt);
                None
            }
            Some(s) => {
                let mut left_exp = s(self)?;
                while !self.peek_token_is(&TokenType::Semicolon)
                    && precedence < self.peek_precedence()
                {
                    let infix = match self
                        .infix_parse_fns
                        .get(&self.peek_token.token_type)
                        .copied()
                    {
                        None => return Some(left_exp),
                        Some(f) => f,
                    };

                    self.next_token();
                    left_exp = infix(self, left_exp).unwrap();
                }
                Some(left_exp)
            }
        }
    }

    fn parse_integer_literal(&mut self) -> Option<Expression> {
        match self.cur_token.literal.parse::<i64>() {
            Ok(value) => Some(Expression::IntegerLiteral(ast::IntegerLiteral {
                token: self.cur_token.clone(),
                value: value,
            })),
            Err(_) => {
                self.errors.push(format!(
                    "could not parse {} as integer",
                    self.cur_token.literal
                ));
                None
            }
        }
    }

    fn parse_expression_statement(&mut self) -> Statement {
        let mut stmt = ast::ExpressionStatement {
            token: self.cur_token.clone(),
            expression: None,
        };

        stmt.expression = self.parse_expression(Precedence::Lowest);

        if self.peek_token_is(&TokenType::Semicolon) {
            self.next_token();
        }

        Statement::Expression(stmt)
    }

    fn parse_statement(&mut self) -> Option<Statement> {
        match self.cur_token.token_type {
            TokenType::Let => Some(self.parse_let_statement()?),
            TokenType::Return => Some(self.parse_return_statement()),
            _ => Some(self.parse_expression_statement()),
        }
    }

    pub fn parse_program(&mut self) -> Option<ast::Program> {
        let mut program = ast::Program { statements: vec![] };
        while self.cur_token.token_type != TokenType::EOF {
            let statement = self.parse_statement();
            if let Some(stmt) = statement {
                program.statements.push(stmt);
            }
            self.next_token();
        }

        Some(program)
    }
}

#[cfg(test)]
mod tests {
    use crate::lexer::lexer::Lexer;

    use super::*;

    #[derive(Copy, Clone)]
    enum Expected<'a> {
        Int(i64),
        // Int32(i32),
        Str(&'a str),
        Bool(bool),
    }

    fn literal_expression_helper(exp: &Expression, expected: Expected) {
        match expected {
            // Expected::Int32(e) => integer_literal_helper(exp, e as i64),
            Expected::Int(e) => integer_literal_helper(exp, e),
            Expected::Str(e) => identifier_helper(exp, e),
            Expected::Bool(e) => boolean_helper(exp, e),
        }
    }

    fn boolean_helper(exp: &Expression, value: bool) {
        assert!(
            matches!(exp, Expression::Boolean(_)),
            "exp is not Boolean Expression"
        );

        if let Expression::Boolean(ident) = exp {
            assert_eq!(
                ident.value, value,
                "ident.Value not {}. got {}",
                value, ident.value
            );
        }
    }

    fn let_test_helper(s: &Statement, name: &str) {
        assert_eq!(
            s.token_literal(),
            "let",
            "s.TokenLiteral not 'let'. got={}",
            s.token_literal()
        );

        assert!(matches!(s, Statement::Let(_)), "s not *ast.LetStatement.");

        if let Statement::Let(let_stmt) = s {
            assert_eq!(
                let_stmt.name.value.to_string(),
                name,
                "letStmt.Name.Value not '{name}'. got={}",
                let_stmt.name.value
            );

            assert_eq!(
                let_stmt.name.token_literal(),
                name,
                "s.Name not '{name}'. got={}",
                let_stmt.name
            );
        }
    }

    fn integer_literal_helper(il: &Expression, value: i64) {
        assert!(
            matches!(il, Expression::IntegerLiteral(_)),
            "il not *ast.IntegerLiteral."
        );

        if let Expression::IntegerLiteral(integ) = il {
            assert_eq!(
                integ.value, value,
                "integ.Value not {}. got {}",
                value, integ.value
            );
            assert_eq!(
                integ.token_literal(),
                value.to_string(),
                "integ.TokenLiteral not {}. got {}",
                value,
                integ.value
            );
        }
    }

    fn identifier_helper(exp: &Expression, value: &str) {
        assert!(
            matches!(exp, Expression::Identifier(_)),
            "exp not *ast.Identifier."
        );

        if let Expression::Identifier(ident) = exp {
            assert_eq!(
                ident.value.to_string(),
                value,
                "ident.Value not {}. got {}",
                value,
                ident.value
            );

            assert_eq!(
                ident.token_literal(),
                value,
                "ident.TokenLiteral not {}. got {}",
                value,
                ident.token_literal()
            );
        }
    }

    fn infix_expression_helper(exp: &Expression, left: Expected, operator: &str, right: Expected) {
        assert!(
            matches!(exp, Expression::Infix(_)),
            "exp is not ast.InfixExpression."
        );

        if let Expression::Infix(op_exp) = exp {
            literal_expression_helper(&*op_exp.left, left);

            assert_eq!(
                op_exp.operator.to_string(),
                operator,
                "exp.Operator is not '{}'. got {}",
                operator,
                op_exp.operator
            );

            literal_expression_helper(&*op_exp.right, right);
        }
    }

    fn check_parser_error(p: Parser) {
        if p.errors.is_empty() {
            return;
        }

        eprintln!("Parser has {} errors", p.errors.len());
        for msg in p.errors.iter() {
            eprintln!("Parser error: {msg}");
        }
        panic!()
    }

    #[test]
    fn test_let_statement() {
        struct TestCase<'a> {
            input: &'a str,
            expected_identifier: &'a str,
            expected_value: Expected<'a>,
        }

        let tests: [TestCase; 3] = [
            TestCase {
                input: "let x = 5;",
                expected_identifier: "x",
                expected_value: Expected::Int(5),
            },
            TestCase {
                input: "let y = true",
                expected_identifier: "y",
                expected_value: Expected::Bool(true),
            },
            TestCase {
                input: "let foobar = y;",
                expected_identifier: "foobar",
                expected_value: Expected::Str("y"),
            },
        ];

        for tt in tests.iter() {
            let lexer = Lexer::new(tt.input);
            let mut parser = Parser::new(lexer);

            let program = parser.parse_program().expect("Parse program is None");
            check_parser_error(parser);
            assert_eq!(
                program.statements.len(),
                1,
                "program.statements does not contain 1 statements. got {}",
                program.statements.len()
            );

            let stmt = &program.statements[0];
            let_test_helper(stmt, tt.expected_identifier);

            assert!(
                matches!(stmt, Statement::Let(_)),
                "exp is not ast.InfixExpression."
            );

            if let Statement::Let(val) = stmt {
                literal_expression_helper(val.value.as_ref().unwrap(), tt.expected_value);
            }
        }
    }

    #[test]
    fn test_return_statement() {
        let input = "
        return 5;
        return 10;
        return 993322;
        ";

        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer);

        let program = parser.parse_program().expect("Parse program is None");
        check_parser_error(parser);
        assert_eq!(
            program.statements.len(),
            3,
            "program.statements does not contain 3 statements. got={}",
            program.statements.len()
        );

        for stmt in program.statements.iter() {
            if matches!(stmt, Statement::Return(_)) {
                eprintln!("stmt not *ast.returnStatement.");
                continue;
            }

            if let Statement::Return(statement) = stmt {
                assert_eq!(
                    statement.token_literal(),
                    "return",
                    "returnStmt.TokenLiteral not 'return', got {}",
                    statement.token_literal()
                );
            }
        }
    }

    #[test]
    fn test_identifier_expression() {
        let input = "foobar;";

        let l = Lexer::new(input);
        let mut p = Parser::new(l);
        let program = p.parse_program().expect("Program is none");
        check_parser_error(p);

        assert_eq!(
            program.statements.len(),
            1,
            "program has not enough statements. got {}",
            program.statements.len()
        );

        assert!(
            matches!(program.statements[0], Statement::Expression(_)),
            "program.Statements[0] is not ast.ExpressionStatement."
        );

        if let Statement::Expression(stmt) = &program.statements[0] {
            literal_expression_helper(stmt.expression.as_ref().unwrap(), Expected::Str("foobar"));
        }
    }

    #[test]
    fn test_integer_literal_expression() {
        let input = "5;";

        let l = Lexer::new(input.into());
        let mut p = Parser::new(l);
        let program = p.parse_program().expect("Program is none");
        check_parser_error(p);

        assert_eq!(
            program.statements.len(),
            1,
            "program has not enough statements. got {}",
            program.statements.len()
        );

        assert!(
            matches!(program.statements[0], Statement::Expression(_)),
            "program.Statements[0] is not ast.ExpressionStatement."
        );

        if let Statement::Expression(stmt) = &program.statements[0] {
            literal_expression_helper(stmt.expression.as_ref().unwrap(), Expected::Int(5));
        }
    }

    #[test]
    fn test_boolean_expression() {
        let input = "true;";

        let l = Lexer::new(input.into());
        let mut p = Parser::new(l);
        let program = p.parse_program().expect("Program is none");
        check_parser_error(p);

        assert_eq!(
            program.statements.len(),
            1,
            "program has not enough statements. got {}",
            program.statements.len()
        );

        assert!(
            matches!(program.statements[0], Statement::Expression(_)),
            "program.Statements[0] is not ast.ExpressionStatement."
        );

        if let Statement::Expression(stmt) = &program.statements[0] {
            literal_expression_helper(stmt.expression.as_ref().unwrap(), Expected::Bool(true));
        }
    }

    #[test]
    fn test_prefix_expression() {
        struct TestCase<'a> {
            input: &'a str,
            operator: &'a str,
            integer_value: i64,
        }

        let prefix_tests: [TestCase; 2] = [
            TestCase {
                input: "!5;",
                operator: "!",
                integer_value: 5,
            },
            TestCase {
                input: "-15;",
                operator: "-",
                integer_value: 15,
            },
        ];

        for tt in prefix_tests.iter() {
            let l = Lexer::new(tt.input);
            let mut p = Parser::new(l);
            let program = p.parse_program().expect("Program is none");
            check_parser_error(p);

            assert_eq!(
                program.statements.len(),
                1,
                "program has not enough statements. got {}",
                program.statements.len()
            );

            assert!(
                matches!(program.statements[0], Statement::Expression(_)),
                "program.Statements[0] is not ast.ExpressionStatement."
            );

            if let Statement::Expression(stmt) = &program.statements[0] {
                assert!(stmt.expression.is_some(), "Expression is None");

                if let Some(expression) = &stmt.expression {
                    assert!(
                        matches!(expression, Expression::Prefix(_)),
                        "program.Statements[0] is not ast.ExpressionStatement."
                    );

                    if let Expression::Prefix(exp) = expression {
                        assert_eq!(
                            exp.operator.to_string(),
                            tt.operator,
                            "exp.Operator is not '{}'. got {}",
                            tt.operator,
                            exp.operator
                        );

                        assert!(exp.right.is_some(), "Expression Right is None");
                        if let Some(e) = &*exp.right {
                            integer_literal_helper(&e, tt.integer_value)
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_parsing_infix_expression() {
        struct TestCase<'a> {
            input: &'a str,
            left_value: i64,
            operator: &'a str,
            right_value: i64,
        }

        let infix_tests: [TestCase; 8] = [
            TestCase {
                input: "5 + 5;",
                left_value: 5,
                operator: "+",
                right_value: 5,
            },
            TestCase {
                input: "5 - 5;",
                left_value: 5,
                operator: "-",
                right_value: 5,
            },
            TestCase {
                input: "5 * 5;",
                left_value: 5,
                operator: "*",
                right_value: 5,
            },
            TestCase {
                input: "5 / 5;",
                left_value: 5,
                operator: "/",
                right_value: 5,
            },
            TestCase {
                input: "5 > 5;",
                left_value: 5,
                operator: ">",
                right_value: 5,
            },
            TestCase {
                input: "5 < 5;",
                left_value: 5,
                operator: "<",
                right_value: 5,
            },
            TestCase {
                input: "5 == 5;",
                left_value: 5,
                operator: "==",
                right_value: 5,
            },
            TestCase {
                input: "5 != 5;",
                left_value: 5,
                operator: "!=",
                right_value: 5,
            },
        ];

        for tt in infix_tests.iter() {
            let l = Lexer::new(tt.input);
            let mut p = Parser::new(l);

            let program = p.parse_program().expect("Program is None");
            check_parser_error(p);

            assert_eq!(
                program.statements.len(),
                1,
                "program.Statements does not contain {} statements. got {}",
                1,
                program.statements.len()
            );

            assert!(
                matches!(program.statements[0], Statement::Expression(_)),
                "program.Statements[0] is not ast.ExpressionStatement."
            );

            if let Statement::Expression(stmt) = &program.statements[0] {
                infix_expression_helper(
                    &stmt.expression.as_ref().expect("stmt.expression is None"),
                    Expected::Int(tt.left_value),
                    tt.operator,
                    Expected::Int(tt.right_value),
                );
            }
        }
    }

    #[test]
    fn test_operator_precedence_parsing() {
        struct TestCase<'a> {
            input: &'a str,
            expected: &'a str,
        }

        let tests: [TestCase; 27] = [
            TestCase {
                input: "-a * b",
                expected: "((-a) * b)",
            },
            TestCase {
                input: "!-a",
                expected: "(!(-a))",
            },
            TestCase {
                input: "a + b + c",
                expected: "((a + b) + c)",
            },
            TestCase {
                input: "a + b - c",
                expected: "((a + b) - c)",
            },
            TestCase {
                input: "a * b * c",
                expected: "((a * b) * c)",
            },
            TestCase {
                input: "a * b / c",
                expected: "((a * b) / c)",
            },
            TestCase {
                input: "a + b / c",
                expected: "(a + (b / c))",
            },
            TestCase {
                input: "a + b * c + d / e - f",
                expected: "(((a + (b * c)) + (d / e)) - f)",
            },
            TestCase {
                input: "3 + 4; -5 * 5",
                expected: "(3 + 4)((-5) * 5)",
            },
            TestCase {
                input: "5 > 4 == 3 < 4",
                expected: "((5 > 4) == (3 < 4))",
            },
            TestCase {
                input: "5 < 4 != 3 > 4",
                expected: "((5 < 4) != (3 > 4))",
            },
            TestCase {
                input: "3 + 4 * 5 == 3 * 1 + 4 * 5",
                expected: "((3 + (4 * 5)) == ((3 * 1) + (4 * 5)))",
            },
            TestCase {
                input: "3 + 4 * 5 == 3 * 1 + 4 * 5",
                expected: "((3 + (4 * 5)) == ((3 * 1) + (4 * 5)))",
            },
            TestCase {
                input: "true",
                expected: "true",
            },
            TestCase {
                input: "false",
                expected: "false",
            },
            TestCase {
                input: "3 > 5 == false",
                expected: "((3 > 5) == false)",
            },
            TestCase {
                input: "3 < 5 == true",
                expected: "((3 < 5) == true)",
            },
            TestCase {
                input: "1 + (2 + 3) + 4",
                expected: "((1 + (2 + 3)) + 4)",
            },
            TestCase {
                input: "(5 + 5) * 2",
                expected: "((5 + 5) * 2)",
            },
            TestCase {
                input: "2 / (5 + 5)",
                expected: "(2 / (5 + 5))",
            },
            TestCase {
                input: "-(5 + 5)",
                expected: "(-(5 + 5))",
            },
            TestCase {
                input: "!(true == true)",
                expected: "(!(true == true))",
            },
            TestCase {
                input: "a + add(b * c) + d",
                expected: "((a + add((b * c))) + d)",
            },
            TestCase {
                input: "add(a, b, 1, 2 * 3, 4 + 5, add(6, 7 * 8))",
                expected: "add(a, b, 1, (2 * 3), (4 + 5), add(6, (7 * 8)))",
            },
            TestCase {
                input: "add(a + b + c * d / f + g)",
                expected: "add((((a + b) + ((c * d) / f)) + g))",
            },
            TestCase {
                input: "a * [1, 2, 3, 4][b * c] * d",
                expected: "((a * ([1, 2, 3, 4][(b * c)])) * d)",
            },
            TestCase {
                input: "add(a * b[2], b[1], 2 * [1, 2][1])",
                expected: "add((a * (b[2])), (b[1]), (2 * ([1, 2][1])))",
            },
        ];

        for tt in tests.iter() {
            let l = Lexer::new(tt.input);
            let mut p = Parser::new(l);

            let program = p.parse_program().expect("Program is None");
            check_parser_error(p);

            let actual = program.string();
            assert_eq!(
                actual, tt.expected,
                "expected {}, got {}",
                tt.expected, actual
            )
        }
    }

    #[test]
    fn test_if_expression() {
        let input = "if (x < y) { x }";

        let l = Lexer::new(input);
        let mut p = Parser::new(l);

        let program = p.parse_program().expect("Program is None");
        check_parser_error(p);

        assert_eq!(
            program.statements.len(),
            1,
            "program.Statements does not contain {} statements. got {}",
            1,
            program.statements.len()
        );

        assert!(
            matches!(program.statements[0], Statement::Expression(_)),
            "program.Statements[0] is not ast.ExpressionStatement."
        );

        if let Statement::Expression(stmt) = &program.statements[0] {
            assert!(stmt.expression.is_some(), "Expression is None");
            if let Some(statement) = &stmt.expression {
                assert!(
                    matches!(statement, Expression::If(_)),
                    "program.Statements[0] is not ifExpression."
                );

                if let Expression::If(exp) = statement {
                    infix_expression_helper(
                        &exp.condition,
                        Expected::Str("x"),
                        "<",
                        Expected::Str("y"),
                    );

                    let consequences = &exp.consequence.statements;
                    assert_eq!(
                        consequences.len(),
                        1,
                        "consequence is not 1 statements. got {}",
                        consequences.len()
                    );

                    assert!(
                        matches!(consequences[0], Statement::Expression(_)),
                        "Statements[0] is not ast.ExpressionStatement"
                    );

                    if let Statement::Expression(consequence) = &consequences[0] {
                        identifier_helper(consequence.expression.as_ref().unwrap(), "x");
                    }

                    assert!(exp.alternative.is_none());
                }
            }
        }
    }

    #[test]
    fn test_if_else_expression() {
        let input = "if (x < y) { x } else { y }";

        let l = Lexer::new(input);
        let mut p = Parser::new(l);

        let program = p.parse_program().expect("Program is None");
        check_parser_error(p);

        assert_eq!(
            program.statements.len(),
            1,
            "program.Statements does not contain 1 statement. got {}",
            program.statements.len()
        );

        assert!(
            matches!(program.statements[0], Statement::Expression(_)),
            "program.Statements[0] is not ast.ExpressionStatement.."
        );

        if let Statement::Expression(stmt) = &program.statements[0] {
            match &stmt.expression {
                Some(exp) => {
                    assert!(
                        matches!(exp, Expression::If(_)),
                        "stmt.expression is not Expression::If"
                    );
                    if let Expression::If(exp) = exp {
                        infix_expression_helper(
                            &exp.condition,
                            Expected::Str("x"),
                            "<",
                            Expected::Str("y"),
                        );

                        let consequences = &exp.consequence.statements;
                        assert_eq!(
                            consequences.len(),
                            1,
                            "consequence is not 1 statements. got {}",
                            consequences.len()
                        );

                        assert!(
                            matches!(consequences[0], Statement::Expression(_)),
                            "Statements[0] is not ast.ExpressionStatement.."
                        );

                        if let Statement::Expression(consequence) = &consequences[0] {
                            identifier_helper(consequence.expression.as_ref().unwrap(), "x");

                            match &exp.alternative {
                                Some(alt) => {
                                    assert_eq!(
                                        alt.statements.len(),
                                        1,
                                        "consequence is not 1 statements. got {}",
                                        alt.statements.len()
                                    );

                                    assert!(
                                        matches!(alt.statements[0], Statement::Expression(_)),
                                        "alt.Statements[0] is not ast.ExpressionStatement.."
                                    );
                                    if let Statement::Expression(consequence) = &alt.statements[0] {
                                        identifier_helper(
                                            consequence.expression.as_ref().unwrap(),
                                            "y",
                                        );
                                    }
                                }
                                None => panic!("exp.alternative is None"),
                            }
                        }
                    }
                }
                None => {
                    panic!("stmt.expression is None")
                }
            }
        }
    }

    #[test]
    fn test_function_literal_parsing() {
        let input = "fn(x, y) { x + y; }";

        let l = Lexer::new(input);
        let mut p = Parser::new(l);

        let program = p.parse_program().expect("Program is None");
        check_parser_error(p);

        assert_eq!(
            program.statements.len(),
            1,
            "program.Statements does not contain 1 statements. got {}",
            program.statements.len()
        );

        assert!(
            matches!(program.statements[0], Statement::Expression(_)),
            "program.Statements[0] is not ast.ExpressionStatement."
        );

        if let Statement::Expression(stmt) = &program.statements[0] {
            assert!(stmt.expression.is_some(), "Expression is None");

            if let Some(expression) = &stmt.expression {
                assert!(
                    matches!(expression, Expression::FunctionLiteral(_)),
                    "stmt.expression is not ast.FunctionLiteral."
                );

                if let Expression::FunctionLiteral(function) = expression {
                    assert_eq!(
                        function.parameters.len(),
                        2,
                        "function literal parameters wrong. want 2, got {}",
                        function.parameters.len()
                    );

                    literal_expression_helper(
                        &Expression::Identifier(function.parameters[0].clone()),
                        Expected::Str("x"),
                    );
                    literal_expression_helper(
                        &Expression::Identifier(function.parameters[1].clone()),
                        Expected::Str("y"),
                    );

                    let body = function.body.as_ref().expect("Body is empty");

                    assert_eq!(
                        body.statements.len(),
                        1,
                        "body.Statements does not contain 1 statements. got {}",
                        body.statements.len()
                    );

                    assert!(
                        matches!(body.statements[0], Statement::Expression(_)),
                        "function body stmt is not ast.ExpressionStatement"
                    );

                    if let Statement::Expression(body_stmt) = &body.statements[0] {
                        infix_expression_helper(
                            body_stmt.expression.as_ref().unwrap(),
                            Expected::Str("x"),
                            "+",
                            Expected::Str("y"),
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn test_function_parameter_parsing() {
        struct TestCase<'a> {
            input: &'a str,
            expected_params: Vec<&'a str>,
        }

        let tests: [TestCase; 3] = [
            TestCase {
                input: "fn() {};",
                expected_params: vec![],
            },
            TestCase {
                input: "fn(x) {};",
                expected_params: vec!["x"],
            },
            TestCase {
                input: "fn(x, y, z) {};",
                expected_params: vec!["x", "y", "z"],
            },
        ];

        for tt in tests.iter() {
            let l = Lexer::new(tt.input);
            let mut p = Parser::new(l);

            let program = p.parse_program().expect("Program is None");
            check_parser_error(p);

            assert!(
                matches!(program.statements[0], Statement::Expression(_)),
                "program.Statements[0] is not ast.ExpressionStatement."
            );

            if let Statement::Expression(stmt) = &program.statements[0] {
                assert!(
                    matches!(
                        stmt.expression.as_ref().unwrap(),
                        Expression::FunctionLiteral(_)
                    ),
                    "stmt.expression is not ast.FunctionLiteral."
                );

                if let Some(Expression::FunctionLiteral(function)) = &stmt.expression {
                    assert_eq!(
                        function.parameters.len(),
                        tt.expected_params.len(),
                        "length parameters wrong. want {}, got {}",
                        tt.expected_params.len(),
                        function.parameters.len()
                    );

                    for (i, ident) in tt.expected_params.iter().enumerate() {
                        literal_expression_helper(
                            &Expression::Identifier(function.parameters[i].clone()),
                            Expected::Str(ident),
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn test_call_expression_parsing() {
        let input = "add(1, 2 * 3, 4 + 5);";

        let l = Lexer::new(input);
        let mut p = Parser::new(l);

        let program = p.parse_program().expect("Program is None");
        check_parser_error(p);

        assert_eq!(
            program.statements.len(),
            1,
            "program.Statements does not contain 1 statements. got {}",
            program.statements.len()
        );

        assert!(
            matches!(program.statements[0], Statement::Expression(_)),
            "program.Statements[0] is not ast.ExpressionStatement."
        );

        if let Statement::Expression(stmt) = &program.statements[0] {
            assert!(
                matches!(stmt.expression.as_ref().unwrap(), Expression::Call(_)),
                "stmt.Expression is not ast.CallExpression."
            );

            if let Some(Expression::Call(exp)) = &stmt.expression {
                identifier_helper(exp.function.as_ref(), "add");

                assert_eq!(
                    exp.arguments.len(),
                    3,
                    "wrong length of arguments. got {}",
                    exp.arguments.len()
                );

                literal_expression_helper(&exp.arguments[0], Expected::Int(1));
                infix_expression_helper(&exp.arguments[1], Expected::Int(2), "*", Expected::Int(3));
                infix_expression_helper(&exp.arguments[2], Expected::Int(4), "+", Expected::Int(5));
            }
        }
    }

    #[test]
    fn test_string_literal_expression() {
        let input = "\"hello world\";";

        let l = Lexer::new(input);
        let mut p = Parser::new(l);
        let program = p.parse_program().expect("Program is None");
        check_parser_error(p);

        assert!(
            matches!(program.statements[0], Statement::Expression(_)),
            "program.Statements[0] is not ast.ExpressionStatement."
        );
        if let Statement::Expression(stmt) = &program.statements[0] {
            assert!(
                matches!(
                    stmt.expression.as_ref().expect("Expression is empty"),
                    Expression::String(_)
                ),
                "exp not *ast.StringLiteral."
            );

            if let Some(Expression::String(literal)) = &stmt.expression {
                assert_eq!(
                    literal.value, "hello world",
                    "literal.Value not hello world. got={}",
                    literal.value
                )
            }
        }
    }

    #[test]
    fn test_parsing_array_literal() {
        let input = "[1, 2 * 2, 3 + 3]";

        let l = Lexer::new(input);
        let mut p = Parser::new(l);
        let program = p.parse_program().expect("Program is None");

        match &program.statements[0] {
            Statement::Expression(stmt) => match stmt.expression.as_ref().unwrap() {
                Expression::Array(array) => {
                    assert_eq!(
                        array.elements.len(),
                        3,
                        "len(array.Elements) not 3. got={}",
                        array.elements.len()
                    );
                    integer_literal_helper(&array.elements[0], 1);
                    infix_expression_helper(
                        &array.elements[1],
                        Expected::Int(2),
                        "*",
                        Expected::Int(2),
                    );
                    infix_expression_helper(
                        &array.elements[2],
                        Expected::Int(3),
                        "+",
                        Expected::Int(3),
                    );
                }
                _ => panic!("exp not ast.ArrayLiteral."),
            },
            _ => panic!("program.statements[0] is not *ast.ExpressionStatement"),
        }
    }

    #[test]
    fn test_parsing_index_expression() {
        let input = "myArray[1 + 1]";

        let l = Lexer::new(input);
        let mut p = Parser::new(l);
        let program = p.parse_program().expect("Program is None");
        check_parser_error(p);

        match &program.statements[0] {
            Statement::Expression(stmt) => match stmt.expression.as_ref().unwrap() {
                Expression::Index(index_exp) => {
                    identifier_helper(&index_exp.left, "myArray");
                    infix_expression_helper(
                        &index_exp.index,
                        Expected::Int(1),
                        "+",
                        Expected::Int(1),
                    );
                }
                _ => panic!("exp not *ast.IndexExpression."),
            },
            _ => panic!("stmt not *ast.ExpressionStatement"),
        }
    }

    #[test]
    fn test_parsing_hash_literals_string_key() {
        let input = r#"{"one": 1, "two": 2, "three": 3}"#;

        let l = Lexer::new(input);
        let mut p = Parser::new(l);
        let program = p.parse_program().expect("Program is None");
        check_parser_error(p);

        match &program.statements[0] {
            Statement::Expression(stmt) => match stmt.expression.as_ref().unwrap() {
                Expression::Hash(hash) => {
                    assert_eq!(
                        hash.pairs.len(),
                        3,
                        "hash.Pairs has wrong length. got {}",
                        hash.pairs.len()
                    );

                    let expected: HashMap<String, i64> = HashMap::from([
                        (String::from("one"), 1),
                        (String::from("two"), 2),
                        (String::from("three"), 3),
                    ]);
                    for fake_hash in hash.pairs.iter() {
                        match &fake_hash.key {
                            Expression::String(s) => {
                                let expected_value =
                                    expected.get(&s.value).expect("Could not get value");
                                integer_literal_helper(&fake_hash.value, *expected_value);
                            }
                            _ => panic!("key is not ast.StringLiteral."),
                        }
                    }
                }
                _ => panic!("exp is not ast.HashLiteral."),
            },
            _ => panic!("program.statements[0] not Statement::Expression"),
        }
    }

    #[test]
    fn test_parsing_empty_hash_literal() {
        let input = "{}";

        let l = Lexer::new(input);
        let mut p = Parser::new(l);
        let program = p.parse_program().expect("Program is None");
        check_parser_error(p);

        match &program.statements[0] {
            Statement::Expression(stmt) => match stmt.expression.as_ref().unwrap() {
                Expression::Hash(hash) => {
                    assert_eq!(
                        hash.pairs.len(),
                        0,
                        "hash.Pairs has wrong length. got {}",
                        hash.pairs.len()
                    );
                }
                _ => panic!("exp is not ast.HashLiteral."),
            },
            _ => panic!("program.statements[0] not Statement::Expression"),
        }
    }

    #[test]
    fn test_parsing_hash_literals_with_expressions() {
        let input = r#"{"one": 0 + 1, "two": 10 - 8, "three": 15 / 5}"#;

        let l = Lexer::new(input);
        let mut p = Parser::new(l);
        let program = p.parse_program().expect("Program is None");
        check_parser_error(p);

        match &program.statements[0] {
            Statement::Expression(stmt) => match stmt.expression.as_ref().unwrap() {
                Expression::Hash(hash) => {
                    assert_eq!(
                        hash.pairs.len(),
                        3,
                        "hash.Pairs has wrong length. got {}",
                        hash.pairs.len()
                    );

                    fn match_fn(key: &str, exp: &Expression) {
                        match key {
                            "one" => infix_expression_helper(
                                exp,
                                Expected::Int(0),
                                "+",
                                Expected::Int(1),
                            ),
                            "two" => infix_expression_helper(
                                exp,
                                Expected::Int(10),
                                "-",
                                Expected::Int(8),
                            ),
                            "three" => infix_expression_helper(
                                exp,
                                Expected::Int(15),
                                "/",
                                Expected::Int(5),
                            ),
                            _ => panic!("unknown test"),
                        }
                    }
                    for fake_hash in hash.pairs.iter() {
                        match &fake_hash.key {
                            Expression::String(s) => match_fn(&s.value, &fake_hash.value),
                            _ => panic!("key is not ast.StringLiteral."),
                        }
                    }
                }
                _ => panic!("exp is not ast.HashLiteral."),
            },
            _ => panic!("program.statements[0] not Statement::Expression"),
        }
    }
}
