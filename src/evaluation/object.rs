use std::{cell::RefCell, collections::HashMap, fmt, rc::Rc};

use crate::parser::ast;

#[derive(Clone)]
pub enum Object {
    Integer(Integer),
    Boolean(Boolean),
    Return(Return),
    Function(Function),
    Null(Null),
    Error(Error),
}

#[derive(Clone)]
pub struct Integer {
    pub value: i64,
}

#[derive(Clone)]
pub struct Boolean {
    pub value: bool,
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
            Self::Return(_) => write!(f, "RETURN"),
            Self::Function(_) => write!(f, "FUNCTION"),
            Self::Null(_) => write!(f, "NULL"),
            Self::Error(_) => write!(f, "ERROR"),
        }
    }
}

impl fmt::Display for Integer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "INTEGER")
    }
}

impl Object {
    pub fn inspect(&self) -> String {
        match self {
            Self::Integer(i) => i.inspect(),
            Self::Boolean(b) => b.inspect(),
            Self::Return(r) => r.inspect(),
            Self::Function(f) => f.inspect(),
            Self::Null(n) => n.inspect(),
            Self::Error(e) => e.inspect(),
        }
    }
}

impl Null {
    fn inspect(&self) -> String {
        "null".to_string()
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
