//! Source: src/interceptors/crud-response.interceptor.ts.

use serde::Serialize;
use serde_json::Value;

use crate::enums::CrudActions;
use crate::interfaces::{MergedCrudOptions, SerializeOptions};

pub struct CrudResponseInterceptor;

impl CrudResponseInterceptor {
    pub fn action_to_dto_name(action: CrudActions) -> &'static str {
        match action {
            CrudActions::ReadAll => "getMany",
            CrudActions::ReadOne => "get",
            CrudActions::CreateMany => "createMany",
            CrudActions::CreateOne => "create",
            CrudActions::UpdateOne => "update",
            CrudActions::ReplaceOne => "replace",
            CrudActions::DeleteAll | CrudActions::DeleteOne => "delete",
            CrudActions::RecoverOne => "recover",
        }
    }

    pub fn serialize_value(
        crud_options: &MergedCrudOptions,
        action: CrudActions,
        data: Value,
    ) -> Value {
        let Some(dto) = crud_options.serialize.by_action(action) else {
            return data;
        };
        if dto.is_disabled() {
            return data;
        }
        data
    }

    pub fn serialize<T: Serialize>(
        crud_options: &MergedCrudOptions,
        action: CrudActions,
        data: &T,
    ) -> serde_json::Result<Value> {
        let value = serde_json::to_value(data)?;
        Ok(Self::serialize_value(crud_options, action, value))
    }
}

pub const ACTION_TO_DTO_NAME_MAP: [(CrudActions, &str); 9] = [
    (CrudActions::ReadAll, "getMany"),
    (CrudActions::ReadOne, "get"),
    (CrudActions::CreateMany, "createMany"),
    (CrudActions::CreateOne, "create"),
    (CrudActions::UpdateOne, "update"),
    (CrudActions::ReplaceOne, "replace"),
    (CrudActions::DeleteAll, "delete"),
    (CrudActions::DeleteOne, "delete"),
    (CrudActions::RecoverOne, "recover"),
];

pub fn dto_name_from_serialize_options(
    serialize: &SerializeOptions,
    action: CrudActions,
) -> Option<&str> {
    serialize
        .by_action(action)
        .and_then(|target| target.type_name())
}
