use crate::parser::ast::Expression;

#[derive(Clone)]
pub struct FakeHash {
    pub key: Expression,
    pub value: Expression,
}

impl FakeHash {
    pub fn new(key: Expression, value: Expression) -> FakeHash {
        FakeHash { key, value }
    }

    pub fn string(&self) -> String {
        format!("{}:{}", self.key.string(), self.value.string())
    }
}
