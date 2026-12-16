//! Source: src/crud/swagger.helper.ts.

use indexmap::IndexMap;
use serde_json::{Value, json};

use crate::interfaces::{MergedCrudOptions, ParamsOptions, RequestQueryBuilderOptions};
use crate::types::BaseRouteName;
use crate::util::pluralize;

pub type SwaggerMeta = Value;

pub struct Swagger;

impl Swagger {
    pub fn operations_map(model_name: &str) -> IndexMap<BaseRouteName, String> {
        IndexMap::from([
            (
                BaseRouteName::GetManyBase,
                format!("Retrieve multiple {}", pluralize(model_name)),
            ),
            (
                BaseRouteName::GetOneBase,
                format!("Retrieve a single {model_name}"),
            ),
            (
                BaseRouteName::CreateManyBase,
                format!("Create multiple {}", pluralize(model_name)),
            ),
            (
                BaseRouteName::CreateOneBase,
                format!("Create a single {model_name}"),
            ),
            (
                BaseRouteName::UpdateOneBase,
                format!("Update a single {model_name}"),
            ),
            (
                BaseRouteName::ReplaceOneBase,
                format!("Replace a single {model_name}"),
            ),
            (
                BaseRouteName::DeleteOneBase,
                format!("Delete a single {model_name}"),
            ),
            (
                BaseRouteName::RecoverOneBase,
                format!("Recover one {model_name}"),
            ),
        ])
    }

    pub fn create_response_meta(
        name: BaseRouteName,
        options: &MergedCrudOptions,
        swagger_models: &IndexMap<String, String>,
    ) -> SwaggerMeta {
        let model = |key: &str| swagger_models.get(key).cloned().unwrap_or_default();
        match name {
            BaseRouteName::GetOneBase => json!({
                "200": { "description": "Get one base response", "type": model("get") }
            }),
            BaseRouteName::GetManyBase => {
                if options.query.always_paginate {
                    json!({
                        "200": { "description": "Get paginated response", "type": model("getMany") }
                    })
                } else {
                    json!({
                        "200": {
                            "description": "Get many base response",
                            "schema": {
                                "oneOf": [
                                    { "$ref": format!("#/components/schemas/{}", model("getMany")) },
                                    {
                                        "type": "array",
                                        "items": { "$ref": format!("#/components/schemas/{}", model("get")) }
                                    }
                                ]
                            }
                        }
                    })
                }
            }
            BaseRouteName::CreateOneBase => json!({
                "201": {
                    "description": "Get create one base response",
                    "schema": { "$ref": format!("#/components/schemas/{}", model("create")) }
                }
            }),
            BaseRouteName::CreateManyBase => json!({
                "201": {
                    "description": "Get create many base response",
                    "schema": { "$ref": format!("#/components/schemas/{}", model("createMany")) }
                }
            }),
            BaseRouteName::DeleteOneBase => {
                if options.routes.delete_one_base.return_deleted {
                    json!({
                        "200": {
                            "description": "Delete one base response",
                            "schema": { "$ref": format!("#/components/schemas/{}", model("delete")) }
                        }
                    })
                } else {
                    json!({ "200": { "description": "Delete one base response" } })
                }
            }
            BaseRouteName::RecoverOneBase => {
                if options.routes.recover_one_base.return_recovered {
                    json!({
                        "200": {
                            "description": "Recover one base response",
                            "schema": { "$ref": format!("#/components/schemas/{}", model("recover")) }
                        }
                    })
                } else {
                    json!({ "200": { "description": "Recover one base response" } })
                }
            }
            BaseRouteName::UpdateOneBase | BaseRouteName::ReplaceOneBase => {
                let key = name.route_action_key();
                json!({
                    "200": {
                        "description": "Response",
                        "schema": { "$ref": format!("#/components/schemas/{}", model(key)) }
                    }
                })
            }
        }
    }

    pub fn create_path_params_meta(options: &ParamsOptions) -> Vec<SwaggerMeta> {
        options
            .iter()
            .map(|(param, option)| {
                json!({
                    "name": param,
                    "required": true,
                    "in": "path",
                    "type": option.param_type.as_ref().map(|ty| ty.as_str()).unwrap_or("string"),
                    "enum": option.enum_values
                })
            })
            .collect()
    }

    pub fn create_query_params_meta(
        name: BaseRouteName,
        options: &MergedCrudOptions,
    ) -> Vec<SwaggerMeta> {
        let names = Self::get_query_params_names();
        let qp = |key: &str, description: &str, schema: Value| {
            json!({
                "name": names.get(key).cloned().unwrap_or_else(|| key.to_owned()),
                "description": description,
                "required": false,
                "in": "query",
                "schema": schema
            })
        };

        let mut many = vec![
            qp(
                "fields",
                "Selects resource fields. Docs",
                json!({"type": "array", "items": {"type": "string"}}),
            ),
            qp(
                "search",
                "Adds search condition. Docs",
                json!({"type": "string"}),
            ),
            qp(
                "filter",
                "Adds filter condition. Docs",
                json!({"type": "array", "items": {"type": "string"}}),
            ),
            qp(
                "or",
                "Adds OR condition. Docs",
                json!({"type": "array", "items": {"type": "string"}}),
            ),
            qp(
                "sort",
                "Adds sort by field. Docs",
                json!({"type": "array", "items": {"type": "string"}}),
            ),
            qp(
                "join",
                "Adds relational resources. Docs",
                json!({"type": "array", "items": {"type": "string"}}),
            ),
            qp(
                "limit",
                "Limit amount of resources. Docs",
                json!({"type": "integer"}),
            ),
            qp(
                "offset",
                "Offset amount of resources. Docs",
                json!({"type": "integer"}),
            ),
            qp(
                "page",
                "Page portion of resources. Docs",
                json!({"type": "integer"}),
            ),
            qp(
                "cache",
                "Reset cache (if was enabled). Docs",
                json!({"type": "integer", "minimum": 0, "maximum": 1}),
            ),
        ];
        if options.query.soft_delete {
            many.push(qp(
                "includeDeleted",
                "Include deleted. Docs",
                json!({"type": "integer", "minimum": 0, "maximum": 1}),
            ));
        }

        match name {
            BaseRouteName::GetManyBase => many,
            BaseRouteName::GetOneBase => {
                let mut one = vec![
                    qp(
                        "fields",
                        "Selects resource fields. Docs",
                        json!({"type": "array", "items": {"type": "string"}}),
                    ),
                    qp(
                        "join",
                        "Adds relational resources. Docs",
                        json!({"type": "array", "items": {"type": "string"}}),
                    ),
                    qp(
                        "cache",
                        "Reset cache (if was enabled). Docs",
                        json!({"type": "integer", "minimum": 0, "maximum": 1}),
                    ),
                ];
                if options.query.soft_delete {
                    one.push(qp(
                        "includeDeleted",
                        "Include deleted. Docs",
                        json!({"type": "integer", "minimum": 0, "maximum": 1}),
                    ));
                }
                one
            }
            _ => Vec::new(),
        }
    }

    pub fn get_query_params_names() -> IndexMap<String, String> {
        Self::query_params_names_from_options(&crate::module::RequestQueryBuilder::get_options())
    }

    pub fn query_params_names_from_options(
        options: &RequestQueryBuilderOptions,
    ) -> IndexMap<String, String> {
        options
            .param_names_map
            .keys()
            .map(|key| (key.clone(), options.param_name(key).to_owned()))
            .collect()
    }
}

pub fn api_property(options: Option<Value>) -> Value {
    json!({ "apiProperty": options.unwrap_or(Value::Null) })
}
