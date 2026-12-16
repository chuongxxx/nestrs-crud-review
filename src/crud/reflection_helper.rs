//! Source: src/crud/reflection.helper.ts.

use indexmap::IndexMap;
use once_cell::sync::Lazy;
use serde_json::Value;
use std::sync::RwLock;

use crate::constants::{
    ACTION_NAME_METADATA, CRUD_AUTH_OPTIONS_METADATA, CRUD_OPTIONS_METADATA,
    OVERRIDE_METHOD_METADATA, PARSED_BODY_METADATA, PARSED_CRUD_REQUEST_KEY,
};
use crate::enums::CrudActions;
use crate::interfaces::{AuthOptions, BaseRoute, MergedCrudOptions};
use crate::types::BaseRouteName;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteArgMetadata {
    pub index: usize,
    pub param_type: String,
    pub data: Option<String>,
    pub pipes: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct HandlerMetadata {
    pub custom: IndexMap<String, Value>,
    pub route: Option<BaseRoute>,
    pub interceptors: Vec<String>,
    pub route_args: IndexMap<String, RouteArgMetadata>,
    pub route_arg_types: Vec<String>,
    pub action: Option<CrudActions>,
    pub override_route: Option<BaseRouteName>,
    pub parsed_body_index: Option<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct TargetMetadata {
    pub custom: IndexMap<String, Value>,
    pub crud_options: Option<MergedCrudOptions>,
    pub crud_auth_options: Option<AuthOptions>,
    pub handlers: IndexMap<String, HandlerMetadata>,
}

static METADATA: Lazy<RwLock<IndexMap<String, TargetMetadata>>> =
    Lazy::new(|| RwLock::new(IndexMap::new()));

pub struct R;

impl R {
    pub fn set(metadata_key: impl Into<String>, metadata_value: Value, target: impl Into<String>) {
        let mut store = METADATA.write().expect("crud metadata lock poisoned");
        store
            .entry(target.into())
            .or_default()
            .custom
            .insert(metadata_key.into(), metadata_value);
    }

    pub fn get(metadata_key: &str, target: &str) -> Option<Value> {
        METADATA
            .read()
            .expect("crud metadata lock poisoned")
            .get(target)
            .and_then(|target| target.custom.get(metadata_key).cloned())
    }

    pub fn create_custom_route_arg(
        param_type: impl Into<String>,
        index: usize,
        pipes: Vec<String>,
        data: Option<String>,
    ) -> IndexMap<String, RouteArgMetadata> {
        let param_type = param_type.into();
        let mut metadata = IndexMap::new();
        metadata.insert(
            format!("{param_type}:custom:{index}"),
            RouteArgMetadata {
                index,
                param_type,
                data,
                pipes,
            },
        );
        metadata
    }

    pub fn create_route_arg(
        param_type: impl Into<String>,
        index: usize,
        pipes: Vec<String>,
        data: Option<String>,
    ) -> IndexMap<String, RouteArgMetadata> {
        let param_type = param_type.into();
        let mut metadata = IndexMap::new();
        metadata.insert(
            format!("{param_type}:{index}"),
            RouteArgMetadata {
                index,
                param_type,
                data,
                pipes,
            },
        );
        metadata
    }

    pub fn set_parsed_request_arg(index: usize) -> IndexMap<String, RouteArgMetadata> {
        Self::create_custom_route_arg(PARSED_CRUD_REQUEST_KEY, index, Vec::new(), None)
    }

    pub fn set_body_arg(index: usize, pipes: Vec<String>) -> IndexMap<String, RouteArgMetadata> {
        Self::create_route_arg("body", index, pipes, None)
    }

    pub fn set_crud_options(options: MergedCrudOptions, target: impl Into<String>) {
        METADATA
            .write()
            .expect("crud metadata lock poisoned")
            .entry(target.into())
            .or_default()
            .crud_options = Some(options);
    }

    pub fn get_crud_options(target: &str) -> Option<MergedCrudOptions> {
        METADATA
            .read()
            .expect("crud metadata lock poisoned")
            .get(target)
            .and_then(|target| target.crud_options.clone())
    }

    pub fn set_crud_auth_options(options: AuthOptions, target: impl Into<String>) {
        METADATA
            .write()
            .expect("crud metadata lock poisoned")
            .entry(target.into())
            .or_default()
            .crud_auth_options = Some(options);
    }

    pub fn get_crud_auth_options(target: &str) -> Option<AuthOptions> {
        METADATA
            .read()
            .expect("crud metadata lock poisoned")
            .get(target)
            .and_then(|target| target.crud_auth_options.clone())
    }

    pub fn set_route(route: BaseRoute, target: &str, handler: &str) {
        Self::with_handler_mut(target, handler, |metadata| metadata.route = Some(route));
    }

    pub fn set_interceptors(interceptors: Vec<String>, target: &str, handler: &str) {
        Self::with_handler_mut(target, handler, |metadata| {
            metadata.interceptors = interceptors;
        });
    }

    pub fn get_interceptors(target: &str, handler: &str) -> Vec<String> {
        Self::handler(target, handler)
            .map(|handler| handler.interceptors)
            .unwrap_or_default()
    }

    pub fn set_route_args(
        metadata: IndexMap<String, RouteArgMetadata>,
        target: &str,
        handler: &str,
    ) {
        Self::with_handler_mut(target, handler, |handler| handler.route_args = metadata);
    }

    pub fn get_route_args(target: &str, handler: &str) -> IndexMap<String, RouteArgMetadata> {
        Self::handler(target, handler)
            .map(|handler| handler.route_args)
            .unwrap_or_default()
    }

    pub fn set_route_args_types(metadata: Vec<String>, target: &str, handler: &str) {
        Self::with_handler_mut(target, handler, |handler| {
            handler.route_arg_types = metadata;
        });
    }

    pub fn get_route_args_types(target: &str, handler: &str) -> Vec<String> {
        Self::handler(target, handler)
            .map(|handler| handler.route_arg_types)
            .unwrap_or_default()
    }

    pub fn set_action(action: CrudActions, target: &str, handler: &str) {
        Self::with_handler_mut(target, handler, |metadata| metadata.action = Some(action));
        Self::set(
            ACTION_NAME_METADATA,
            Value::String(action.as_str().into()),
            format!("{target}::{handler}"),
        );
    }

    pub fn get_action(target: &str, handler: &str) -> Option<CrudActions> {
        Self::handler(target, handler).and_then(|handler| handler.action)
    }

    pub fn set_override_route(route: BaseRouteName, target: &str, handler: &str) {
        Self::with_handler_mut(target, handler, |metadata| {
            metadata.override_route = Some(route);
        });
        Self::set(
            OVERRIDE_METHOD_METADATA,
            Value::String(route.as_str().into()),
            format!("{target}::{handler}"),
        );
    }

    #[cfg(feature = "native-http")]
    pub(crate) fn overrides(target: &str) -> Vec<(BaseRouteName, String)> {
        METADATA
            .read()
            .expect("crud metadata lock poisoned")
            .get(target)
            .map(|target| {
                target
                    .handlers
                    .iter()
                    .filter_map(|(name, metadata)| {
                        metadata.override_route.map(|route| (route, name.clone()))
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn get_override_route(target: &str, handler: &str) -> Option<BaseRouteName> {
        Self::handler(target, handler).and_then(|handler| handler.override_route)
    }

    pub fn set_parsed_body(index: usize, target: &str, handler: &str) {
        Self::with_handler_mut(target, handler, |metadata| {
            metadata.parsed_body_index = Some(index);
        });
        Self::set(
            PARSED_BODY_METADATA,
            serde_json::json!({ "index": index }),
            format!("{target}::{handler}"),
        );
    }

    pub fn get_parsed_body(target: &str, handler: &str) -> Option<usize> {
        Self::handler(target, handler).and_then(|handler| handler.parsed_body_index)
    }

    pub fn reset() {
        METADATA
            .write()
            .expect("crud metadata lock poisoned")
            .clear();
    }

    fn handler(target: &str, handler: &str) -> Option<HandlerMetadata> {
        METADATA
            .read()
            .expect("crud metadata lock poisoned")
            .get(target)
            .and_then(|target| target.handlers.get(handler).cloned())
    }

    fn with_handler_mut<F>(target: &str, handler: &str, f: F)
    where
        F: FnOnce(&mut HandlerMetadata),
    {
        let mut store = METADATA.write().expect("crud metadata lock poisoned");
        let metadata = store
            .entry(target.to_owned())
            .or_default()
            .handlers
            .entry(handler.to_owned())
            .or_default();
        f(metadata);
    }
}

pub const CRUD_METADATA_KEYS: [&str; 5] = [
    CRUD_OPTIONS_METADATA,
    CRUD_AUTH_OPTIONS_METADATA,
    ACTION_NAME_METADATA,
    OVERRIDE_METHOD_METADATA,
    PARSED_BODY_METADATA,
];
