//! Source: src/enums/crud-actions.enum.ts.

use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CrudActions {
    ReadAll,
    ReadOne,
    CreateOne,
    CreateMany,
    UpdateOne,
    ReplaceOne,
    DeleteOne,
    DeleteAll,
    RecoverOne,
}

impl CrudActions {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ReadAll => "Read-All",
            Self::ReadOne => "Read-One",
            Self::CreateOne => "Create-One",
            Self::CreateMany => "Create-Many",
            Self::UpdateOne => "Update-One",
            Self::ReplaceOne => "Replace-One",
            Self::DeleteOne => "Delete-One",
            Self::DeleteAll => "Delete-All",
            Self::RecoverOne => "Recover-One",
        }
    }
}

impl fmt::Display for CrudActions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for CrudActions {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "Read-All" => Ok(Self::ReadAll),
            "Read-One" => Ok(Self::ReadOne),
            "Create-One" => Ok(Self::CreateOne),
            "Create-Many" => Ok(Self::CreateMany),
            "Update-One" => Ok(Self::UpdateOne),
            "Replace-One" => Ok(Self::ReplaceOne),
            "Delete-One" => Ok(Self::DeleteOne),
            "Delete-All" => Ok(Self::DeleteAll),
            "Recover-One" => Ok(Self::RecoverOne),
            _ => Err(()),
        }
    }
}
