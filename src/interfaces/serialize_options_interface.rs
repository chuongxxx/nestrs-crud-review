//! Source: src/interfaces/serialize-options.interface.ts.

use crate::enums::CrudActions;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SerializeTarget {
    Type(String),
    Disabled,
}

impl SerializeTarget {
    pub fn type_name(&self) -> Option<&str> {
        match self {
            Self::Type(name) => Some(name),
            Self::Disabled => None,
        }
    }

    pub const fn is_disabled(&self) -> bool {
        matches!(self, Self::Disabled)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SerializeOptions {
    pub get_many: Option<SerializeTarget>,
    pub get: Option<SerializeTarget>,
    pub create: Option<SerializeTarget>,
    pub create_many: Option<SerializeTarget>,
    pub update: Option<SerializeTarget>,
    pub replace: Option<SerializeTarget>,
    pub delete: Option<SerializeTarget>,
    pub recover: Option<SerializeTarget>,
}

impl SerializeOptions {
    pub fn by_action(&self, action: CrudActions) -> Option<&SerializeTarget> {
        match action {
            CrudActions::ReadAll => self.get_many.as_ref(),
            CrudActions::ReadOne => self.get.as_ref(),
            CrudActions::CreateOne => self.create.as_ref(),
            CrudActions::CreateMany => self.create_many.as_ref(),
            CrudActions::UpdateOne => self.update.as_ref(),
            CrudActions::ReplaceOne => self.replace.as_ref(),
            CrudActions::DeleteOne | CrudActions::DeleteAll => self.delete.as_ref(),
            CrudActions::RecoverOne => self.recover.as_ref(),
        }
    }
}
