use std::rc::Rc;

use crate::{lexer::token::Token, parser::hash::FakeHash};

#[derive(Clone)]
pub struct ExpressionStatement {
    pub token: Token,
    pub expression: Option<Expression>,
}

#[derive(Clone)]
pub struct Identifier {
    pub token: Token,
    pub value: Rc<str>,
}

#[derive(Clone)]
pub struct LetStatement {
    pub token: Token,
    pub name: Identifier,
    pub value: Option<Expression>,
}

#[derive(Clone)]
pub struct ReturnStatement {
    pub token: Token,
    pub return_value: Option<Expression>,
}

#[derive(Clone)]
pub struct IntegerLiteral {
    pub token: Token,
    pub value: i64,
}

#[derive(Clone)]
pub struct PrefixExpression {
    pub token: Token,
    pub operator: Rc<str>,
    pub right: Box<Option<Expression>>,
}

#[derive(Clone)]
pub struct InfixExpression {
    pub token: Token,
    pub left: Box<Expression>,
    pub operator: Rc<str>,
    pub right: Box<Expression>,
}

#[derive(Clone)]
pub struct Boolean {
    pub token: Token,
    pub value: bool,
}

#[derive(Clone)]
pub struct StringLiteral {
    pub token: Token,
    pub value: String,
}

#[derive(Clone)]
pub struct ArrayLiteral {
    pub token: Token,
    pub elements: Vec<Expression>,
}

#[derive(Clone)]
pub struct BlockStatement {
    pub token: Token,
    pub statements: Vec<Statement>,
}

#[derive(Clone)]
pub struct IfExpression {
    pub token: Token,
    pub condition: Box<Expression>,
    pub consequence: BlockStatement,
    pub alternative: Option<BlockStatement>,
}

#[derive(Clone)]
pub struct FunctionLiteral {
    pub token: Token,
    pub parameters: Vec<Identifier>,
    pub body: Option<BlockStatement>,
}

#[derive(Clone)]
pub struct CallExpression {
    pub token: Token,
    pub function: Box<Expression>,
    pub arguments: Vec<Expression>,
}

#[derive(Clone)]
pub struct IndexExpression {
    pub token: Token,
    pub left: Box<Expression>,
    pub index: Box<Expression>,
}

#[derive(Clone)]
pub struct HashLiteral {
    pub token: Token,
    pub pairs: Vec<FakeHash>,
}

pub struct Program {
    pub statements: Vec<Statement>,
}

pub enum Node {
    Program(Program),
    Statement(Statement),
    Expression(Expression),
}

#[derive(Clone)]
pub enum Statement {
    Expression(ExpressionStatement),
    Block(BlockStatement),
    Let(LetStatement),
    Return(ReturnStatement),
}

#[derive(Clone)]
pub enum Expression {
    Infix(InfixExpression),
    Prefix(PrefixExpression),
    If(IfExpression),
    FunctionLiteral(FunctionLiteral),
    Call(CallExpression),
    Identifier(Identifier),
    Boolean(Boolean),
    String(StringLiteral),
    Array(ArrayLiteral),
    Hash(HashLiteral),
    Index(IndexExpression),
    IntegerLiteral(IntegerLiteral),
}

impl Statement {
    pub fn token_literal(&self) -> &str {
        match self {
            Statement::Let(s) => s.token_literal(),
            Statement::Return(s) => s.token_literal(),
            Statement::Expression(s) => s.token_literal(),
            Statement::Block(s) => s.token_literal(),
        }
    }

    pub fn string(&self) -> String {
        match self {
            Statement::Let(s) => s.string(),
            Statement::Return(s) => s.string(),
            Statement::Expression(s) => s.string(),
            Statement::Block(s) => s.string(),
        }
    }
}

impl Expression {
    pub fn token_literal(&self) -> &str {
        match self {
            Expression::Infix(expr) => expr.token_literal(),
            Expression::Prefix(expr) => expr.token_literal(),
            Expression::If(expr) => expr.token_literal(),
            Expression::FunctionLiteral(expr) => expr.token_literal(),
            Expression::Call(expr) => expr.token_literal(),
            Expression::Identifier(expr) => expr.token_literal(),
            Expression::Boolean(expr) => expr.token_literal(),
            Expression::String(expr) => expr.token_literal(),
            Expression::IntegerLiteral(expr) => expr.token_literal(),
            Expression::Array(expr) => expr.token_literal(),
            Expression::Index(expr) => expr.token_literal(),
            Expression::Hash(expr) => expr.token_literal(),
        }
    }

    pub fn string(&self) -> String {
        match self {
            Expression::Infix(expr) => expr.string(),
            Expression::Prefix(expr) => expr.string(),
            Expression::If(expr) => expr.string(),
            Expression::FunctionLiteral(expr) => expr.string(),
            Expression::Call(expr) => expr.string(),
            Expression::Identifier(expr) => expr.string(),
            Expression::Boolean(expr) => expr.string(),
            Expression::String(expr) => expr.string(),
            Expression::IntegerLiteral(expr) => expr.string(),
            Expression::Array(expr) => expr.string(),
            Expression::Index(expr) => expr.string(),
            Expression::Hash(expr) => expr.string(),
        }
    }
}

impl ExpressionStatement {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        match &self.expression {
            Some(es) => es.string(),
            None => "".to_string(),
        }
    }

    fn statement_node(&self) {}
}

impl InfixExpression {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        format!(
            "({} {} {})",
            self.left.string(),
            self.operator,
            self.right.string()
        )
    }

    fn expression_node(&self) {}
}

impl PrefixExpression {
    pub fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        format!(
            "({}{})",
            self.operator,
            match &*self.right {
                Some(s) => s.string(),
                None => "".to_string(),
            }
        )
    }

    fn expression_node(&self) {}
}

impl Identifier {
    pub fn token_literal(&self) -> &str {
        &self.token.literal
    }

    pub fn string(&self) -> String {
        self.value.to_string()
    }

    fn expression_node(&self) {}
}

impl std::fmt::Display for Identifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "token: {}, value: {}", self.token, self.value)
    }
}

impl BlockStatement {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    pub fn string(&self) -> String {
        self.statements.iter().map(|s| s.string()).collect()
    }

    fn statement_node(&self) {}
}

impl IfExpression {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        let mut out = String::from(format!(
            "if {} {}",
            self.condition.string(),
            self.consequence.string()
        ));

        if self.alternative.is_some() {
            out.push_str("else ");
            out.push_str(&self.alternative.as_ref().unwrap().string());
        }

        out
    }

    fn expression_node(&self) {}
}

impl FunctionLiteral {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        format!(
            "({}) {}",
            self.parameters
                .iter()
                .map(|p| p.string())
                .collect::<Vec<String>>()
                .join(", "),
            self.body.as_ref().unwrap().string()
        )
    }

    fn expression_node(&self) {}
}

impl CallExpression {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        format!(
            "{}({})",
            self.function.string(),
            self.arguments
                .iter()
                .map(|p| p.string())
                .collect::<Vec<String>>()
                .join(", "),
        )
    }

    fn expression_node(&self) {}
}

impl Boolean {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        self.token.literal.to_string()
    }

    fn expression_node(&self) {}
}

impl StringLiteral {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        self.token.literal.to_string()
    }

    fn expression_node(&self) {}
}

impl ArrayLiteral {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        format!(
            "[{}]",
            self.elements
                .iter()
                .map(|e| e.string())
                .collect::<Vec<_>>()
                .join(", ")
        )
    }

    fn expression_node(&self) {}
}

impl HashLiteral {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        format!(
            "{{{}}}",
            self.pairs
                .iter()
                .map(|m| m.string())
                .collect::<Vec<_>>()
                .join(", ")
        )
    }

    fn expression_node(&self) {}
}

impl IndexExpression {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        format!("({}[{}])", self.left.string(), self.index.string())
    }

    fn expression_node(&self) {}
}

impl LetStatement {
    pub fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        format!(
            "{} {} = {};",
            self.token_literal(),
            self.name.string(),
            match &self.value {
                Some(value) => value.string(),
                None => "".to_string(),
            }
        )
    }

    fn statement_node(&self) {}
}

impl ReturnStatement {
    pub fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        format!(
            "{}{};",
            self.token_literal(),
            match &self.return_value {
                Some(value) => value.string(),
                None => "".to_string(),
            }
        )
    }

    fn statement_node(&self) {}
}

impl IntegerLiteral {
    pub fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        self.token.literal.to_string()
    }

    fn expression_node(&self) {}
}

impl Program {
    fn token_literal(&self) -> &str {
        match self.statements.first() {
            Some(stmt) => stmt.token_literal(),
            None => "",
        }
    }

    pub fn string(&self) -> String {
        self.statements.iter().map(|s| s.string()).collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::lexer::token::{Token, TokenType};

    use super::*;

    #[test]
    fn test_string() {
        let program = Program {
            statements: vec![Statement::Let(LetStatement {
                token: Token {
                    token_type: TokenType::Let,
                    literal: "let".into(),
                },
                name: Identifier {
                    token: Token {
                        token_type: TokenType::Ident,
                        literal: "myVar".into(),
                    },
                    value: "myVar".into(),
                },
                value: Some(Expression::Identifier(Identifier {
                    token: Token {
                        token_type: TokenType::Ident,
                        literal: "anotherVar".into(),
                    },
                    value: "anotherVar".into(),
                })),
            })],
        };

        assert_eq!(
            program.string(),
            "let myVar = anotherVar;",
            "program.String() wrong. got={}",
            program.string()
        )
    }
}
