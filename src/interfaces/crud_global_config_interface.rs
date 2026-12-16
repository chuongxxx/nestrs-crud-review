//! Source: src/interfaces/crud-global-config.interface.ts.

use super::{
    AuthGlobalOptions, ParamsOptions, QueryOptions, RequestQueryBuilderOptions, RoutesOptions,
    SerializeOptions,
};

#[derive(Debug, Clone, Default)]
pub struct CrudGlobalConfig {
    pub query_parser: Option<RequestQueryBuilderOptions>,
    pub auth: AuthGlobalOptions,
    pub routes: RoutesOptions,
    pub params: ParamsOptions,
    pub query: QueryOptions,
    pub serialize: SerializeOptions,
}
