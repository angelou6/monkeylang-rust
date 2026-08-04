use std::{cell::RefCell, collections::HashMap, fmt, rc::Rc};

use crate::parser::ast;

type BuiltInFunc = fn(Vec<Object>) -> Object;

#[derive(Hash, Eq, PartialEq, Clone)]
pub enum Hashable {
    Integer(Integer),
    Boolean(Boolean),
    String(StringLiteral),
}

#[derive(Clone)]
pub enum Object {
    Integer(Integer),
    Boolean(Boolean),
    String(StringLiteral),
    Return(Return),
    Function(Function),
    Null(Null),
    Error(Error),
    Array(Array),
    Hash(Hash),
    BuiltIn(BuiltIn),
}

#[derive(Hash, Eq, PartialEq, Clone)]
pub struct Integer {
    pub value: i64,
}

#[derive(Hash, Eq, PartialEq, Clone)]
pub struct Boolean {
    pub value: bool,
}

#[derive(Hash, Eq, PartialEq, Clone)]
pub struct StringLiteral {
    pub value: String,
}

#[derive(Clone)]
pub struct BuiltIn {
    pub func: BuiltInFunc,
}

#[derive(Clone)]
pub struct Return {
    pub value: Box<Object>,
}

#[derive(Clone)]
pub struct Error {
    pub message: String,
}

#[derive(Clone)]
pub struct Null;

#[derive(Clone)]
pub struct Function {
    pub parameters: Vec<ast::Identifier>,
    pub body: ast::BlockStatement,
    pub env: Rc<RefCell<Enviroment>>,
}

#[derive(Clone)]
pub struct Array {
    pub elements: Vec<Object>,
}

#[derive(Clone)]
pub struct Hash {
    pub pairs: HashMap<Hashable, Object>,
}

impl TryFrom<Object> for Hashable {
    type Error = Error;

    fn try_from(obj: Object) -> Result<Self, Self::Error> {
        match obj {
            Object::Integer(i) => Ok(Hashable::Integer(i)),
            Object::Boolean(b) => Ok(Hashable::Boolean(b)),
            Object::String(s) => Ok(Hashable::String(s)),
            other => Err(Error {
                message: format!("Expected hashable, found {other}"),
            }),
        }
    }
}

#[derive(Clone)]
pub struct Enviroment {
    store: HashMap<String, Object>,
    pub outer: Option<Rc<RefCell<Enviroment>>>,
}

impl Enviroment {
    pub fn new() -> Self {
        Self {
            store: HashMap::new(),
            outer: None,
        }
    }

    pub fn new_enclosed_enviroment(outer: &Rc<RefCell<Enviroment>>) -> Self {
        Self {
            store: HashMap::new(),
            outer: Some(Rc::clone(outer)),
        }
    }

    pub fn get(&self, key: &str) -> Option<Object> {
        match self.store.get(key) {
            Some(value) => Some(value.clone()),
            None => match &self.outer {
                Some(outer) => outer.borrow().get(key),
                None => None,
            },
        }
    }

    pub fn set(&mut self, name: &str, val: Object) -> Option<Object> {
        self.store.insert(name.to_string(), val)
    }
}

impl fmt::Display for Object {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Integer(_) => write!(f, "INTEGER"),
            Self::Boolean(_) => write!(f, "BOOLEAN"),
            Self::String(_) => write!(f, "STRING"),
            Self::Return(_) => write!(f, "RETURN"),
            Self::Function(_) => write!(f, "FUNCTION"),
            Self::Null(_) => write!(f, "NULL"),
            Self::Error(_) => write!(f, "ERROR"),
            Self::BuiltIn(_) => write!(f, "BUILTIN"),
            Self::Array(_) => write!(f, "ARRAY"),
            Self::Hash(_) => write!(f, "HASH"),
        }
    }
}

impl fmt::Display for Integer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "INTEGER")
    }
}

impl fmt::Display for StringLiteral {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "STRING")
    }
}

impl Hashable {
    fn string(&self) -> String {
        match self {
            Self::Integer(i) => i.inspect(),
            Self::Boolean(b) => b.inspect(),
            Self::String(s) => s.inspect(),
        }
    }
}

impl Object {
    pub fn inspect(&self) -> String {
        match self {
            Self::Integer(i) => i.inspect(),
            Self::Boolean(b) => b.inspect(),
            Self::String(s) => s.inspect(),
            Self::Return(r) => r.inspect(),
            Self::Function(f) => f.inspect(),
            Self::Null(n) => n.inspect(),
            Self::Error(e) => e.inspect(),
            Self::BuiltIn(b) => b.inspect(),
            Self::Array(a) => a.inspect(),
            Self::Hash(h) => h.inspect(),
        }
    }
}

impl Null {
    fn inspect(&self) -> String {
        "null".to_string()
    }
}

impl BuiltIn {
    fn inspect(&self) -> String {
        "builtin function".to_string()
    }
}

impl Array {
    fn inspect(&self) -> String {
        format!(
            "[{}]",
            self.elements
                .iter()
                .map(|e| e.inspect())
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

impl Hash {
    fn inspect(&self) -> String {
        format!(
            "{{{}}}",
            self.pairs
                .iter()
                .map(|(key, val)| format!("{}: {}", key.string(), val.inspect()))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

impl Function {
    fn inspect(&self) -> String {
        format!(
            "fn ({}) {{\n{}\n}}",
            self.parameters
                .iter()
                .map(|p| p.string())
                .collect::<Vec<_>>()
                .join(", "),
            self.body.string()
        )
    }
}

impl Integer {
    fn inspect(&self) -> String {
        self.value.to_string()
    }
}

impl Boolean {
    fn inspect(&self) -> String {
        self.value.to_string()
    }
}

impl StringLiteral {
    fn inspect(&self) -> String {
        self.value.clone()
    }
}

impl Return {
    fn inspect(&self) -> String {
        self.value.inspect()
    }
}

impl Error {
    fn inspect(&self) -> String {
        format!("Error: {}", self.message)
    }
}
