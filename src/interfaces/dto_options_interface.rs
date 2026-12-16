//! Source: src/interfaces/dto-options.interface.ts.

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DtoOptions {
    pub create: Option<String>,
    pub update: Option<String>,
    pub replace: Option<String>,
}

impl DtoOptions {
    pub fn for_action(&self, action: &str) -> Option<&str> {
        match action {
            "create" => self.create.as_deref(),
            "update" => self.update.as_deref(),
            "replace" => self.replace.as_deref(),
            _ => None,
        }
    }
}
