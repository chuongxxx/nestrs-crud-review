//! Source: src/interfaces/query-options.interface.ts.

use indexmap::IndexMap;

use crate::types::QueryFilterOption;

use super::{QueryFields, QuerySort};

#[derive(Debug, Clone, Default)]
pub struct QueryOptions {
    pub allow: Option<QueryFields>,
    pub exclude: Option<QueryFields>,
    pub persist: Option<QueryFields>,
    pub filter: Option<QueryFilterOption>,
    pub join: JoinOptions,
    pub sort: Vec<QuerySort>,
    pub limit: Option<usize>,
    pub max_limit: Option<usize>,
    pub cache: Option<Option<usize>>,
    pub always_paginate: bool,
    pub soft_delete: bool,
}

pub type JoinOptions = IndexMap<String, JoinOption>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JoinOption {
    pub alias: Option<String>,
    pub allow: Option<QueryFields>,
    pub eager: bool,
    pub exclude: Option<QueryFields>,
    pub persist: Option<QueryFields>,
    pub select: Option<bool>,
    pub required: bool,
}
