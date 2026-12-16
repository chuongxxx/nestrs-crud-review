//! Source: src/interfaces/model-options.interface.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelOptions {
    pub type_name: String,
}

impl ModelOptions {
    pub fn new(type_name: impl Into<String>) -> Self {
        Self {
            type_name: type_name.into(),
        }
    }
}
