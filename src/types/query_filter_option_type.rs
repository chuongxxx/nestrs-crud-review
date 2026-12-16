//! Source: src/types/query-filter-option.type.ts.

use std::sync::Arc;

use crate::interfaces::{QueryFilter, SCondition};

pub type QueryFilterFunction =
    Arc<dyn Fn(Option<&SCondition>, bool) -> Option<SCondition> + Send + Sync + 'static>;

#[derive(Clone)]
pub enum QueryFilterOption {
    Filters(Vec<QueryFilter>),
    Condition(SCondition),
    Function(QueryFilterFunction),
}

impl std::fmt::Debug for QueryFilterOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Filters(filters) => f.debug_tuple("Filters").field(filters).finish(),
            Self::Condition(condition) => f.debug_tuple("Condition").field(condition).finish(),
            Self::Function(_) => f.write_str("Function(<callback>)"),
        }
    }
}
