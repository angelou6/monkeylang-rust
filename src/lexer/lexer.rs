use std::rc::Rc;

use crate::lexer::token::{Token, TokenType};

static NULL_BYTE: char = '\0';

pub struct Lexer<'a> {
    input: &'a str,
    position: usize,
    read_position: usize,
    ch: char,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut lexer = Self {
            input: input,
            position: 0,
            read_position: 0,
            ch: NULL_BYTE,
        };
        lexer.read_char();
        lexer
    }

    fn skip_whitespace(&mut self) {
        while self.ch.is_whitespace() {
            self.read_char();
        }
    }

    fn peek_char(&self) -> char {
        if self.read_position >= self.input.len() {
            NULL_BYTE
        } else {
            self.input.chars().nth(self.read_position).unwrap()
        }
    }

    fn read_char(&mut self) {
        if self.read_position >= self.input.len() {
            self.ch = NULL_BYTE;
        } else {
            self.ch = self.input.chars().nth(self.read_position).unwrap()
        }
        self.position = self.read_position;
        self.read_position += 1;
    }

    fn read_identifier(&mut self) -> &str {
        let position = self.position;
        while self.ch.is_alphabetic() {
            self.read_char();
        }
        &self.input[position..self.position]
    }

    fn read_number(&mut self) -> &str {
        let position = self.position;
        while self.ch.is_numeric() {
            self.read_char();
        }
        &self.input[position..self.position]
    }

    fn read_string(&mut self) -> String {
        let position = self.position.clone() + 1;

        loop {
            self.read_char();
            if self.ch == '"' || self.ch == NULL_BYTE {
                break;
            }
        }
        self.input[position..self.position].to_string()
    }

    pub fn next_token(&mut self) -> Token {
        let mut tok = Token::new(TokenType::EOF, "".to_owned());
        self.skip_whitespace();

        match self.ch {
            '+' => tok = Token::new(TokenType::Plus, self.ch.to_string()),
            '-' => tok = Token::new(TokenType::Minus, self.ch.to_string()),
            '/' => tok = Token::new(TokenType::Slash, self.ch.to_string()),
            '*' => tok = Token::new(TokenType::Asterisk, self.ch.to_string()),
            '<' => tok = Token::new(TokenType::Lt, self.ch.to_string()),
            '>' => tok = Token::new(TokenType::Gt, self.ch.to_string()),
            ';' => tok = Token::new(TokenType::Semicolon, self.ch.to_string()),
            ':' => tok = Token::new(TokenType::Colon, self.ch.to_string()),
            ',' => tok = Token::new(TokenType::Comma, self.ch.to_string()),
            '(' => tok = Token::new(TokenType::Lparen, self.ch.to_string()),
            ')' => tok = Token::new(TokenType::Rparen, self.ch.to_string()),
            '{' => tok = Token::new(TokenType::Lbrace, self.ch.to_string()),
            '}' => tok = Token::new(TokenType::Rbrace, self.ch.to_string()),
            '[' => tok = Token::new(TokenType::Lbracket, self.ch.to_string()),
            ']' => tok = Token::new(TokenType::Rbracket, self.ch.to_string()),
            '"' => tok = Token::new(TokenType::String, self.read_string()),
            '=' => {
                tok = if self.peek_char() == '=' {
                    self.read_char();
                    Token::new(TokenType::Eq, "==")
                } else {
                    Token::new(TokenType::Assign, self.ch.to_string())
                }
            }
            '!' => {
                tok = if self.peek_char() == '=' {
                    self.read_char();
                    Token::new(TokenType::NotEq, "!=".to_owned())
                } else {
                    Token::new(TokenType::Bang, self.ch.to_string())
                }
            }
            '\0' => tok = Token::new(TokenType::EOF, self.ch.to_string()),
            _ => {
                if self.ch.is_alphabetic() {
                    tok.literal = Rc::from(self.read_identifier());
                    tok.token_type = TokenType::lookup_ident(&tok.literal);
                    return tok;
                } else if self.ch.is_numeric() {
                    tok.literal = Rc::from(self.read_number());
                    tok.token_type = TokenType::Int;
                    return tok;
                } else {
                    tok = Token::new(TokenType::Illegal, self.ch.to_string())
                }
            }
        }
        self.read_char();
        return tok;
    }
}

// This is why tests should be in their own files...
#[cfg(test)]
mod tests {
    use crate::lexer::token::TokenType;

    use super::*;
    #[test]
    fn test_next_token() {
        struct TestCase<'a> {
            expected_token: TokenType,
            expected_literal: &'a str,
        }

        let input = "let five = 5;
        let ten = 10;

        let add = fn (x, y) {
            x + y;
        };

        let result = add(five, ten);
        !-/*5;
        5 < 10 > 5;

        if (5 < 10) {
            return true;
        } else {
            return false;
        }

        10 == 10;
        10 != 9;
        \"foobar\"
        \"foo bar\"
        [1, 2];
        {\"foo\": \"bar\"}
        ";

        let test_cases: [TestCase; 87] = [
            TestCase {
                expected_token: TokenType::Let,
                expected_literal: "let",
            },
            TestCase {
                expected_token: TokenType::Ident,
                expected_literal: "five",
            },
            TestCase {
                expected_token: TokenType::Assign,
                expected_literal: "=",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "5",
            },
            TestCase {
                expected_token: TokenType::Semicolon,
                expected_literal: ";",
            },
            TestCase {
                expected_token: TokenType::Let,
                expected_literal: "let",
            },
            TestCase {
                expected_token: TokenType::Ident,
                expected_literal: "ten",
            },
            TestCase {
                expected_token: TokenType::Assign,
                expected_literal: "=",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "10",
            },
            TestCase {
                expected_token: TokenType::Semicolon,
                expected_literal: ";",
            },
            TestCase {
                expected_token: TokenType::Let,
                expected_literal: "let",
            },
            TestCase {
                expected_token: TokenType::Ident,
                expected_literal: "add",
            },
            TestCase {
                expected_token: TokenType::Assign,
                expected_literal: "=",
            },
            TestCase {
                expected_token: TokenType::Function,
                expected_literal: "fn",
            },
            TestCase {
                expected_token: TokenType::Lparen,
                expected_literal: "(",
            },
            TestCase {
                expected_token: TokenType::Ident,
                expected_literal: "x",
            },
            TestCase {
                expected_token: TokenType::Comma,
                expected_literal: ",",
            },
            TestCase {
                expected_token: TokenType::Ident,
                expected_literal: "y",
            },
            TestCase {
                expected_token: TokenType::Rparen,
                expected_literal: ")",
            },
            TestCase {
                expected_token: TokenType::Lbrace,
                expected_literal: "{",
            },
            TestCase {
                expected_token: TokenType::Ident,
                expected_literal: "x",
            },
            TestCase {
                expected_token: TokenType::Plus,
                expected_literal: "+",
            },
            TestCase {
                expected_token: TokenType::Ident,
                expected_literal: "y",
            },
            TestCase {
                expected_token: TokenType::Semicolon,
                expected_literal: ";",
            },
            TestCase {
                expected_token: TokenType::Rbrace,
                expected_literal: "}",
            },
            TestCase {
                expected_token: TokenType::Semicolon,
                expected_literal: ";",
            },
            TestCase {
                expected_token: TokenType::Let,
                expected_literal: "let",
            },
            TestCase {
                expected_token: TokenType::Ident,
                expected_literal: "result",
            },
            TestCase {
                expected_token: TokenType::Assign,
                expected_literal: "=",
            },
            TestCase {
                expected_token: TokenType::Ident,
                expected_literal: "add",
            },
            TestCase {
                expected_token: TokenType::Lparen,
                expected_literal: "(",
            },
            TestCase {
                expected_token: TokenType::Ident,
                expected_literal: "five",
            },
            TestCase {
                expected_token: TokenType::Comma,
                expected_literal: ",",
            },
            TestCase {
                expected_token: TokenType::Ident,
                expected_literal: "ten",
            },
            TestCase {
                expected_token: TokenType::Rparen,
                expected_literal: ")",
            },
            TestCase {
                expected_token: TokenType::Semicolon,
                expected_literal: ";",
            },
            TestCase {
                expected_token: TokenType::Bang,
                expected_literal: "!",
            },
            TestCase {
                expected_token: TokenType::Minus,
                expected_literal: "-",
            },
            TestCase {
                expected_token: TokenType::Slash,
                expected_literal: "/",
            },
            TestCase {
                expected_token: TokenType::Asterisk,
                expected_literal: "*",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "5",
            },
            TestCase {
                expected_token: TokenType::Semicolon,
                expected_literal: ";",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "5",
            },
            TestCase {
                expected_token: TokenType::Lt,
                expected_literal: "<",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "10",
            },
            TestCase {
                expected_token: TokenType::Gt,
                expected_literal: ">",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "5",
            },
            TestCase {
                expected_token: TokenType::Semicolon,
                expected_literal: ";",
            },
            TestCase {
                expected_token: TokenType::If,
                expected_literal: "if",
            },
            TestCase {
                expected_token: TokenType::Lparen,
                expected_literal: "(",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "5",
            },
            TestCase {
                expected_token: TokenType::Lt,
                expected_literal: "<",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "10",
            },
            TestCase {
                expected_token: TokenType::Rparen,
                expected_literal: ")",
            },
            TestCase {
                expected_token: TokenType::Lbrace,
                expected_literal: "{",
            },
            TestCase {
                expected_token: TokenType::Return,
                expected_literal: "return",
            },
            TestCase {
                expected_token: TokenType::True,
                expected_literal: "true",
            },
            TestCase {
                expected_token: TokenType::Semicolon,
                expected_literal: ";",
            },
            TestCase {
                expected_token: TokenType::Rbrace,
                expected_literal: "}",
            },
            TestCase {
                expected_token: TokenType::Else,
                expected_literal: "else",
            },
            TestCase {
                expected_token: TokenType::Lbrace,
                expected_literal: "{",
            },
            TestCase {
                expected_token: TokenType::Return,
                expected_literal: "return",
            },
            TestCase {
                expected_token: TokenType::False,
                expected_literal: "false",
            },
            TestCase {
                expected_token: TokenType::Semicolon,
                expected_literal: ";",
            },
            TestCase {
                expected_token: TokenType::Rbrace,
                expected_literal: "}",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "10",
            },
            TestCase {
                expected_token: TokenType::Eq,
                expected_literal: "==",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "10",
            },
            TestCase {
                expected_token: TokenType::Semicolon,
                expected_literal: ";",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "10",
            },
            TestCase {
                expected_token: TokenType::NotEq,
                expected_literal: "!=",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "9",
            },
            TestCase {
                expected_token: TokenType::Semicolon,
                expected_literal: ";",
            },
            TestCase {
                expected_token: TokenType::String,
                expected_literal: "foobar",
            },
            TestCase {
                expected_token: TokenType::String,
                expected_literal: "foo bar",
            },
            TestCase {
                expected_token: TokenType::Lbracket,
                expected_literal: "[",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "1",
            },
            TestCase {
                expected_token: TokenType::Comma,
                expected_literal: ",",
            },
            TestCase {
                expected_token: TokenType::Int,
                expected_literal: "2",
            },
            TestCase {
                expected_token: TokenType::Rbracket,
                expected_literal: "]",
            },
            TestCase {
                expected_token: TokenType::Semicolon,
                expected_literal: ";",
            },
            TestCase {
                expected_token: TokenType::Lbrace,
                expected_literal: "{",
            },
            TestCase {
                expected_token: TokenType::String,
                expected_literal: "foo",
            },
            TestCase {
                expected_token: TokenType::Colon,
                expected_literal: ":",
            },
            TestCase {
                expected_token: TokenType::String,
                expected_literal: "bar",
            },
            TestCase {
                expected_token: TokenType::Rbrace,
                expected_literal: "}",
            },
            TestCase {
                expected_token: TokenType::EOF,
                expected_literal: &NULL_BYTE.to_string(),
            },
        ];

        let mut lexer = Lexer::new(input.into());
        for tt in test_cases.iter() {
            let token = lexer.next_token();
            assert_eq!(token.token_type, tt.expected_token);
            assert_eq!(token.literal.to_string(), tt.expected_literal);
        }
    }
}
