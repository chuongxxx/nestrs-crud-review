//! Source: src/module/crud-config.service.ts.

use once_cell::sync::Lazy;
use std::sync::RwLock;

use crate::interfaces::{
    CrudGlobalConfig, ParamOption, QueryOptions, RequestQueryBuilderOptions, RoutesOptions,
};

static CRUD_CONFIG: Lazy<RwLock<CrudGlobalConfig>> = Lazy::new(|| {
    RwLock::new(CrudGlobalConfig {
        query: QueryOptions {
            always_paginate: false,
            ..QueryOptions::default()
        },
        routes: RoutesOptions::default(),
        ..CrudGlobalConfig::default()
    })
});

static QUERY_BUILDER_OPTIONS: Lazy<RwLock<RequestQueryBuilderOptions>> =
    Lazy::new(|| RwLock::new(RequestQueryBuilderOptions::default()));

pub struct CrudConfigService;

impl CrudConfigService {
    pub fn config() -> CrudGlobalConfig {
        CRUD_CONFIG
            .read()
            .expect("crud config lock poisoned")
            .clone()
    }

    pub fn load(config: CrudGlobalConfig) {
        if let Some(query_parser) = config.query_parser.clone() {
            RequestQueryBuilder::set_options(query_parser);
        }

        let mut current = CRUD_CONFIG.write().expect("crud config lock poisoned");
        merge_global_config(&mut current, config);
    }

    pub fn reset() {
        *CRUD_CONFIG.write().expect("crud config lock poisoned") = CrudGlobalConfig::default();
        RequestQueryBuilder::set_options(RequestQueryBuilderOptions::default());
    }
}

pub struct RequestQueryBuilder;

impl RequestQueryBuilder {
    pub fn set_options(options: RequestQueryBuilderOptions) {
        *QUERY_BUILDER_OPTIONS
            .write()
            .expect("query builder options lock poisoned") = options;
    }

    pub fn get_options() -> RequestQueryBuilderOptions {
        QUERY_BUILDER_OPTIONS
            .read()
            .expect("query builder options lock poisoned")
            .clone()
    }
}

fn merge_global_config(current: &mut CrudGlobalConfig, incoming: CrudGlobalConfig) {
    if incoming.auth.property.is_some() {
        current.auth.property = incoming.auth.property;
    }
    if incoming.auth.class_transform_options.is_some() {
        current.auth.class_transform_options = incoming.auth.class_transform_options;
    }
    if incoming.auth.groups.is_some() {
        current.auth.groups = incoming.auth.groups;
    }

    merge_query_options(&mut current.query, incoming.query);
    merge_routes_options(&mut current.routes, incoming.routes);
    if !incoming.params.is_empty() {
        current.params.extend(incoming.params);
    }
    merge_serialize_options(&mut current.serialize, incoming.serialize);
}

pub(crate) fn merge_query_options(current: &mut QueryOptions, incoming: QueryOptions) {
    if incoming.allow.is_some() {
        current.allow = incoming.allow;
    }
    if incoming.exclude.is_some() {
        current.exclude = incoming.exclude;
    }
    if incoming.persist.is_some() {
        current.persist = incoming.persist;
    }
    if incoming.filter.is_some() {
        current.filter = incoming.filter;
    }
    if !incoming.join.is_empty() {
        current.join.extend(incoming.join);
    }
    if !incoming.sort.is_empty() {
        current.sort = incoming.sort;
    }
    if incoming.limit.is_some() {
        current.limit = incoming.limit;
    }
    if incoming.max_limit.is_some() {
        current.max_limit = incoming.max_limit;
    }
    if incoming.cache.is_some() {
        current.cache = incoming.cache;
    }
    if incoming.always_paginate {
        current.always_paginate = true;
    }
    if incoming.soft_delete {
        current.soft_delete = true;
    }
}

pub(crate) fn merge_routes_options(current: &mut RoutesOptions, incoming: RoutesOptions) {
    if !incoming.exclude.is_empty() {
        current.exclude = incoming.exclude.clone();
    }
    if !incoming.only.is_empty() {
        current.only = incoming.only.clone();
    }

    for route in crate::types::BaseRouteName::ALL {
        let incoming_base = incoming.route(route);
        let current_base = current.route_mut(route);
        if !incoming_base.interceptors.is_empty() {
            current_base.interceptors = incoming_base.interceptors.clone();
        }
        if !incoming_base.decorators.is_empty() {
            current_base.decorators = incoming_base.decorators.clone();
        }
    }

    current.create_one_base.return_shallow |= incoming.create_one_base.return_shallow;
    current.update_one_base.allow_params_override |= incoming.update_one_base.allow_params_override;
    current.update_one_base.return_shallow |= incoming.update_one_base.return_shallow;
    current.replace_one_base.allow_params_override |=
        incoming.replace_one_base.allow_params_override;
    current.replace_one_base.return_shallow |= incoming.replace_one_base.return_shallow;
    current.delete_one_base.return_deleted |= incoming.delete_one_base.return_deleted;
    current.recover_one_base.return_recovered |= incoming.recover_one_base.return_recovered;
}

pub(crate) fn merge_serialize_options(
    current: &mut crate::interfaces::SerializeOptions,
    incoming: crate::interfaces::SerializeOptions,
) {
    if incoming.get_many.is_some() {
        current.get_many = incoming.get_many;
    }
    if incoming.get.is_some() {
        current.get = incoming.get;
    }
    if incoming.create.is_some() {
        current.create = incoming.create;
    }
    if incoming.create_many.is_some() {
        current.create_many = incoming.create_many;
    }
    if incoming.update.is_some() {
        current.update = incoming.update;
    }
    if incoming.replace.is_some() {
        current.replace = incoming.replace;
    }
    if incoming.delete.is_some() {
        current.delete = incoming.delete;
    }
    if incoming.recover.is_some() {
        current.recover = incoming.recover;
    }
}

pub(crate) fn ensure_default_primary_param(params: &mut crate::interfaces::ParamsOptions) {
    if !params.values().any(|param| param.primary) {
        params.insert("id".into(), ParamOption::primary_number("id"));
    }
}
