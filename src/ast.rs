use std::{any::Any, rc::Rc};

use crate::token;

pub trait Node {
    fn token_literal(&self) -> &str;
    fn string(&self) -> String;
}

pub trait Statement: Node {
    fn statement_node(&self);
    fn as_any(&self) -> &dyn Any;
}

pub trait Expression: Node {
    fn expression_node(&self);
    fn as_any(&self) -> &dyn Any;
}

pub struct ExpressionStatement {
    pub token: token::Token,
    pub expression: Option<Box<dyn Expression>>,
}

pub struct Identifier {
    pub token: token::Token,
    pub value: Rc<str>,
}

pub struct LetStatement {
    pub token: token::Token,
    pub name: Identifier,
    pub value: Option<Box<dyn Expression>>,
}

pub struct ReturnStatement {
    pub token: token::Token,
    pub return_value: Option<Box<dyn Expression>>,
}

pub struct IntegerLiteral {
    pub token: token::Token,
    pub value: i64,
}

pub struct PrefixExpression {
    pub token: token::Token,
    pub operator: Rc<str>,
    pub right: Option<Box<dyn Expression>>,
}

pub struct InfixExpression {
    pub token: token::Token,
    pub left: Box<dyn Expression>,
    pub operator: Rc<str>,
    pub right: Box<dyn Expression>,
}

pub struct Boolean {
    pub token: token::Token,
    pub value: bool,
}

pub struct BlockStatement {
    pub token: token::Token,
    pub statements: Vec<Box<dyn Statement>>,
}

pub struct IfExpression {
    pub token: token::Token,
    pub condition: Box<dyn Expression>,
    pub consequence: Option<BlockStatement>,
    pub alternative: Option<BlockStatement>,
}

pub struct FunctionLiteral {
    pub token: token::Token,
    pub parameters: Vec<Identifier>,
    pub body: Option<BlockStatement>,
}

pub struct CallExpression {
    pub token: token::Token,
    pub function: Box<dyn Expression>,
    pub arguments: Vec<Box<dyn Expression>>,
}

pub struct Program {
    pub statements: Vec<Box<dyn Statement>>,
}

impl Node for ExpressionStatement {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        match &self.expression {
            Some(es) => es.string(),
            None => "".to_string(),
        }
    }
}

impl Statement for ExpressionStatement {
    fn statement_node(&self) {}
    fn as_any(&self) -> &dyn Any {
        self as &dyn Any
    }
}

impl Node for InfixExpression {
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
}

impl Expression for InfixExpression {
    fn expression_node(&self) {}
    fn as_any(&self) -> &dyn Any {
        self as &dyn Any
    }
}

impl Node for PrefixExpression {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }
    fn string(&self) -> String {
        format!(
            "({}{})",
            self.operator,
            self.right.as_ref().unwrap().string() // I should probably not do this
        )
    }
}

impl Expression for PrefixExpression {
    fn expression_node(&self) {}
    fn as_any(&self) -> &dyn Any {
        self as &dyn Any
    }
}

impl std::fmt::Display for Identifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "token: {}, value: {}", self.token, self.value)
    }
}

impl Node for BlockStatement {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        self.statements.iter().map(|s| s.string()).collect()
    }
}

impl Statement for BlockStatement {
    fn statement_node(&self) {}

    fn as_any(&self) -> &dyn Any {
        self as &dyn Any
    }
}

impl Node for IfExpression {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        let mut out = String::from(format!(
            "if {} {}",
            self.condition.string(),
            self.consequence
                .as_ref()
                .expect("Consequence is None")
                .string()
        ));

        if self.alternative.is_some() {
            out.push_str("else ");
            out.push_str(&self.alternative.as_ref().unwrap().string());
        }

        out
    }
}

impl Expression for IfExpression {
    fn expression_node(&self) {}

    fn as_any(&self) -> &dyn Any {
        self as &dyn Any
    }
}

impl Node for FunctionLiteral {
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
}

impl Expression for FunctionLiteral {
    fn expression_node(&self) {}

    fn as_any(&self) -> &dyn Any {
        self as &dyn Any
    }
}

impl Node for CallExpression {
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
}

impl Expression for CallExpression {
    fn expression_node(&self) {}

    fn as_any(&self) -> &dyn Any {
        self as &dyn Any
    }
}

impl Node for Identifier {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        self.value.to_string()
    }
}

impl Expression for Identifier {
    fn expression_node(&self) {}

    fn as_any(&self) -> &dyn Any {
        self as &dyn Any
    }
}

impl Node for Boolean {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }

    fn string(&self) -> String {
        self.token.literal.to_string()
    }
}

impl Expression for Boolean {
    fn expression_node(&self) {}

    fn as_any(&self) -> &dyn Any {
        self as &dyn Any
    }
}

impl Node for LetStatement {
    fn token_literal(&self) -> &str {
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
}

impl Statement for LetStatement {
    fn statement_node(&self) {}
    fn as_any(&self) -> &dyn Any {
        self as &dyn Any
    }
}

impl Node for ReturnStatement {
    fn token_literal(&self) -> &str {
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
}

impl Statement for ReturnStatement {
    fn statement_node(&self) {}
    fn as_any(&self) -> &dyn Any {
        self as &dyn Any
    }
}

impl Expression for IntegerLiteral {
    fn expression_node(&self) {}

    fn as_any(&self) -> &dyn Any {
        self as &dyn Any
    }
}

impl Node for IntegerLiteral {
    fn token_literal(&self) -> &str {
        &self.token.literal
    }
    fn string(&self) -> String {
        self.token.literal.to_string()
    }
}

impl Node for Program {
    fn token_literal(&self) -> &str {
        match self.statements.first() {
            Some(stmt) => stmt.token_literal(),
            None => "",
        }
    }

    fn string(&self) -> String {
        self.statements.iter().map(|s| s.string()).collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::token::{Token, TokenType};

    use super::*;

    #[test]
    fn test_string() {
        let program = Program {
            statements: vec![Box::new(LetStatement {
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
                value: Some(Box::new(Identifier {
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
