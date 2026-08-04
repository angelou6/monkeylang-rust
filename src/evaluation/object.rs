use std::{cell::RefCell, collections::HashMap, fmt, rc::Rc};

use crate::parser::ast;

type BuiltInFunc = fn(Vec<Object>) -> Object;

#[derive(Hash, Eq, PartialEq, Clone)]
pub enum Hashable {
    Integer(i64),
    Boolean(bool),
    String(String),
}

#[derive(Clone)]
pub enum Object {
    Integer(i64),
    Boolean(bool),
    String(String),
    Return(Box<Object>),
    Function(Function),
    Null,
    Error(String),
    Array(Vec<Object>),
    Hash(HashMap<Hashable, Object>),
    BuiltIn(BuiltInFunc),
}

#[derive(Clone)]
pub struct Function {
    pub parameters: Vec<ast::Identifier>,
    pub body: ast::BlockStatement,
    pub env: Rc<RefCell<Enviroment>>,
}

impl TryFrom<Object> for Hashable {
    type Error = String;

    fn try_from(obj: Object) -> Result<Self, Self::Error> {
        match obj {
            Object::Integer(i) => Ok(Hashable::Integer(i)),
            Object::Boolean(b) => Ok(Hashable::Boolean(b)),
            Object::String(s) => Ok(Hashable::String(s)),
            other => Err(format!("Expected hashable, found {other}")),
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
            Self::Null => write!(f, "NULL"),
            Self::Error(_) => write!(f, "ERROR"),
            Self::BuiltIn(_) => write!(f, "BUILTIN"),
            Self::Array(_) => write!(f, "ARRAY"),
            Self::Hash(_) => write!(f, "HASH"),
        }
    }
}

impl Hashable {
    fn string(&self) -> String {
        match self {
            Self::Integer(i) => i.to_string(),
            Self::Boolean(b) => b.to_string(),
            Self::String(s) => s.clone(),
        }
    }
}

impl Object {
    pub fn inspect(&self) -> String {
        match self {
            Self::Integer(i) => i.to_string(),
            Self::Boolean(b) => b.to_string(),
            Self::String(s) => s.clone(),
            Self::Return(r) => r.inspect(),
            Self::Function(f) => f.inspect(),
            Self::Null => "null".to_string(),
            Self::Error(message) => format!("Error: {message}"),
            Self::BuiltIn(_) => "builtin function".to_string(),
            Self::Array(elements) => format!(
                "[{}]",
                elements
                    .iter()
                    .map(|e| e.inspect())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Hash(pairs) => format!(
                "{{{}}}",
                pairs
                    .iter()
                    .map(|(key, val)| format!("{}: {}", key.string(), val.inspect()))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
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
