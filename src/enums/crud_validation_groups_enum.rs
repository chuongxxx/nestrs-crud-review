//! Source: src/enums/crud-validation-groups.enum.ts.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CrudValidationGroups {
    Create,
    Update,
}

impl CrudValidationGroups {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Create => "CRUD-CREATE",
            Self::Update => "CRUD-UPDATE",
        }
    }
}
