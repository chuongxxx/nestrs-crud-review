//! Source: src/interceptors/crud-response.interceptor.ts.

use serde::Serialize;
use serde_json::Value;

use crate::enums::CrudActions;
use crate::interfaces::{MergedCrudOptions, SerializeOptions};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
enum ResponseStrategy {
    ExposeAll,
    ExcludeAll,
}

#[derive(Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ResponseOptions {
    strategy: Option<ResponseStrategy>,
    exclude_extraneous_values: bool,
    groups: Option<Vec<String>>,
    version: Option<f64>,
    exclude_prefixes: Option<Vec<String>>,
    expose_default_values: bool,
    expose_unset_fields: bool,
}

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
        Self::serialize_for_request(crud_options, action, data, None).unwrap_or(Value::Null)
    }

    /// Apply the response DTO before any transport-specific envelope is added.
    pub fn serialize_for_request(
        options: &MergedCrudOptions,
        action: CrudActions,
        data: Value,
        request_options: Option<&Value>,
    ) -> serde_json::Result<Value> {
        if options.class_transform_options.is_none() && request_options.is_none() {
            return Ok(data);
        }
        let target = options.serialize.by_action(action);
        let target = if action == CrudActions::ReadAll {
            match target {
                Some(target) if target.is_disabled() => return Ok(data),
                _ if data.is_array() => options.serialize.get.as_ref().or(target),
                _ => target.or(options.serialize.get.as_ref()),
            }
        } else {
            target
        };
        let Some(name) = target.and_then(|target| target.type_name()) else {
            return Ok(data);
        };
        let mut values = serde_json::Map::new();
        for source in [options.class_transform_options.as_ref(), request_options]
            .into_iter()
            .flatten()
        {
            values.extend(serde_json::from_value::<serde_json::Map<String, Value>>(
                source.clone(),
            )?);
        }
        let settings: ResponseOptions = serde_json::from_value(Value::Object(values))?;
        let settings = class_transformer::ClassTransformOptions {
            excludeExtraneousValues: settings.exclude_extraneous_values,
            groups: settings.groups,
            version: settings.version,
            excludePrefixes: settings.exclude_prefixes,
            exposeDefaultValues: settings.expose_default_values,
            exposeUnsetFields: settings.expose_unset_fields,
            strategy: settings.strategy.map(|strategy| match strategy {
                ResponseStrategy::ExposeAll => class_transformer::Strategy::exposeAll,
                ResponseStrategy::ExcludeAll => class_transformer::Strategy::excludeAll,
            }),
            ..Default::default()
        };
        use class_transformer::{
            TransformationType, transform_operation_executor::TransformOperationExecutor,
        };
        let read =
            TransformOperationExecutor::new(TransformationType::PLAIN_TO_CLASS, settings.clone());
        let write = TransformOperationExecutor::new(TransformationType::CLASS_TO_PLAIN, settings);
        let transform = |value| {
            let instance = read.transform(None, value, Some(name), None, false, 0);
            write.transform(None, instance, Some(name), None, false, 0)
        };
        if action == CrudActions::ReadAll && data.is_object() {
            let mut page: crate::GetManyDefaultResponse<Value> = serde_json::from_value(data)?;
            page.data = page.data.into_iter().map(transform).collect();
            serde_json::to_value(page)
        } else {
            Ok(transform(data))
        }
    }

    pub fn serialize<T: Serialize>(
        crud_options: &MergedCrudOptions,
        action: CrudActions,
        data: &T,
    ) -> serde_json::Result<Value> {
        let value = serde_json::to_value(data)?;
        Self::serialize_for_request(crud_options, action, value, None)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CrudOptions, ModelOptions, SerializeTarget};
    use serde_json::json;

    #[test]
    fn transformation_is_opt_in_and_invalid_options_never_return_private_fields() {
        let mut config: MergedCrudOptions = CrudOptions::new(ModelOptions::new("Row")).into();
        config.serialize.get = Some(SerializeTarget::Type("Row".into()));
        let row = json!({"private":true});
        let single = CrudActions::ReadOne;
        assert_eq!(
            CrudResponseInterceptor::serialize_value(&config, single, row.clone()),
            row
        );
        config.class_transform_options = Some(json!({"groups":false}));
        assert!(CrudResponseInterceptor::serialize(&config, single, &row).is_err());
        assert!(CrudResponseInterceptor::serialize_value(&config, single, row.clone()).is_null());
        config.serialize.get = Some(SerializeTarget::Disabled);
        assert_eq!(
            CrudResponseInterceptor::serialize_value(&config, single, row.clone()),
            row
        );
    }
}
