//! Source: src/types/base-route-name.type.ts.

use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BaseRouteName {
    GetManyBase,
    GetOneBase,
    CreateOneBase,
    CreateManyBase,
    UpdateOneBase,
    ReplaceOneBase,
    DeleteOneBase,
    RecoverOneBase,
}

impl BaseRouteName {
    pub const ALL: [Self; 8] = [
        Self::GetManyBase,
        Self::GetOneBase,
        Self::CreateOneBase,
        Self::CreateManyBase,
        Self::UpdateOneBase,
        Self::ReplaceOneBase,
        Self::DeleteOneBase,
        Self::RecoverOneBase,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::GetManyBase => "getManyBase",
            Self::GetOneBase => "getOneBase",
            Self::CreateOneBase => "createOneBase",
            Self::CreateManyBase => "createManyBase",
            Self::UpdateOneBase => "updateOneBase",
            Self::ReplaceOneBase => "replaceOneBase",
            Self::DeleteOneBase => "deleteOneBase",
            Self::RecoverOneBase => "recoverOneBase",
        }
    }

    pub const fn route_action_key(self) -> &'static str {
        match self {
            Self::GetManyBase => "getMany",
            Self::GetOneBase => "get",
            Self::CreateOneBase => "create",
            Self::CreateManyBase => "createMany",
            Self::UpdateOneBase => "update",
            Self::ReplaceOneBase => "replace",
            Self::DeleteOneBase => "delete",
            Self::RecoverOneBase => "recover",
        }
    }
}

impl fmt::Display for BaseRouteName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for BaseRouteName {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "getManyBase" => Ok(Self::GetManyBase),
            "getOneBase" => Ok(Self::GetOneBase),
            "createOneBase" => Ok(Self::CreateOneBase),
            "createManyBase" => Ok(Self::CreateManyBase),
            "updateOneBase" => Ok(Self::UpdateOneBase),
            "replaceOneBase" => Ok(Self::ReplaceOneBase),
            "deleteOneBase" => Ok(Self::DeleteOneBase),
            "recoverOneBase" => Ok(Self::RecoverOneBase),
            _ => Err(()),
        }
    }
}
