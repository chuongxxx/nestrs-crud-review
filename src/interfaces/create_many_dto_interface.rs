//! Source: src/interfaces/create-many-dto.interface.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateManyDto<T> {
    pub bulk: Vec<T>,
}

impl<T> CreateManyDto<T> {
    pub fn new(bulk: Vec<T>) -> Self {
        Self { bulk }
    }
}
