//! Source: src/interfaces/crud-options.interface.ts.

use super::{
    AuthOptions, ClassTransformOptions, DtoOptions, ModelOptions, ParamsOptions, QueryOptions,
    RoutesOptions, SerializeOptions,
};

#[derive(Debug, Clone, Default)]
pub struct CrudRequestOptions {
    pub query: QueryOptions,
    pub routes: RoutesOptions,
    pub params: ParamsOptions,
}

#[derive(Debug, Clone)]
pub struct CrudOptions {
    pub model: ModelOptions,
    pub dto: DtoOptions,
    pub serialize: SerializeOptions,
    pub query: QueryOptions,
    pub routes: RoutesOptions,
    pub routes_factory: Option<String>,
    pub params: ParamsOptions,
    pub validation: Option<bool>,
    pub class_transform_options: Option<ClassTransformOptions>,
}

impl CrudOptions {
    pub fn new(model: ModelOptions) -> Self {
        Self {
            model,
            dto: DtoOptions::default(),
            serialize: SerializeOptions::default(),
            query: QueryOptions::default(),
            routes: RoutesOptions::default(),
            routes_factory: None,
            params: ParamsOptions::new(),
            validation: None,
            class_transform_options: None,
        }
    }
}

/// Lazily produce the schema name and its transitive OpenAPI components.
/// Plain CRUD users never need to depend on a specific documentation crate.
pub type OpenApiModel = fn() -> (String, serde_json::Value);

#[derive(Debug, Clone)]
pub struct MergedCrudOptions {
    /// Documented HTTP envelopes, independent of the serialized item DTOs.
    pub swagger_responses: SerializeOptions,
    pub openapi: std::collections::BTreeMap<&'static str, OpenApiModel>,
    pub model: ModelOptions,
    pub dto: DtoOptions,
    pub serialize: SerializeOptions,
    pub query: QueryOptions,
    pub routes: RoutesOptions,
    pub routes_factory: Option<String>,
    pub params: ParamsOptions,
    pub validation: Option<bool>,
    pub class_transform_options: Option<ClassTransformOptions>,
    pub auth: AuthOptions,
}

impl From<CrudOptions> for MergedCrudOptions {
    fn from(value: CrudOptions) -> Self {
        Self {
            swagger_responses: Default::default(),
            openapi: Default::default(),
            model: value.model,
            dto: value.dto,
            serialize: value.serialize,
            query: value.query,
            routes: value.routes,
            routes_factory: value.routes_factory,
            params: value.params,
            validation: value.validation,
            class_transform_options: value.class_transform_options,
            auth: AuthOptions::default(),
        }
    }
}

impl MergedCrudOptions {
    pub fn request_options(&self) -> CrudRequestOptions {
        CrudRequestOptions {
            query: self.query.clone(),
            routes: self.routes.clone(),
            params: self.params.clone(),
        }
    }
}
