use std::rc::Rc;

#[derive(PartialEq, Debug, Clone, Eq, PartialOrd, Ord, Hash)]
pub enum TokenType {
    Illegal,
    EOF,

    Ident,
    Int,
    True,
    False,
    String,

    Assign,
    Plus,
    Minus,
    Bang,
    Asterisk,
    Slash,

    Lt,
    Gt,

    Eq,
    NotEq,

    Comma,
    Colon,
    Semicolon,

    Lparen,
    Rparen,
    Lbrace,
    Rbrace,
    Lbracket,
    Rbracket,

    Function,
    Let,
    If,
    Else,
    Return,
}

impl std::fmt::Display for TokenType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl TokenType {
    fn keywords(ident: &str) -> Option<Self> {
        match ident {
            "fn" => Some(Self::Function),
            "let" => Some(Self::Let),
            "true" => Some(Self::True),
            "false" => Some(Self::False),
            "if" => Some(Self::If),
            "else" => Some(Self::Else),
            "return" => Some(Self::Return),
            _ => None,
        }
    }

    pub fn lookup_ident(ident: &str) -> Self {
        match Self::keywords(ident) {
            Some(keyword) => keyword,
            None => Self::Ident,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub literal: Rc<str>,
}

impl Token {
    pub fn new(token_type: TokenType, literal: impl Into<Rc<str>>) -> Self {
        Self {
            token_type: token_type,
            literal: literal.into(),
        }
    }
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "token_type: {}, literal: {}",
            self.token_type, self.literal
        )
    }
}
