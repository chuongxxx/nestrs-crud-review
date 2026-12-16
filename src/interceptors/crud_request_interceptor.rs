//! Source: src/interceptors/crud-request.interceptor.ts.

use indexmap::IndexMap;
use serde_json::{Value, json};

use crate::enums::CrudActions;
use crate::interfaces::{
    CrudRequest, CrudRequestOptions, MergedCrudOptions, ParamOptionType, ParsedRequestParams,
    QueryFilter, QueryMap, QueryParamName, QuerySort, QuerySortOrder, RequestQueryException,
    RequestQueryParser, SCondition,
};
use crate::types::QueryFilterOption;

pub struct CrudRequestInterceptor;

#[derive(Debug, Clone)]
pub struct PreparedCrudRequest {
    pub parsed: crud_request::ParsedRequestParams,
    pub options: CrudRequestOptions,
}

impl CrudRequestInterceptor {
    pub fn intercept_parts(
        query: &QueryMap,
        params: Option<&IndexMap<String, String>>,
        crud_options: &MergedCrudOptions,
        action: CrudActions,
        request_value: Option<&Value>,
    ) -> Result<CrudRequest, RequestQueryException> {
        let request = Self::prepare(query, params, crud_options, action, request_value)?;
        let parsed = request.parsed;
        let legacy_filters = |filters: Vec<crud_request::QueryFilter>| {
            filters
                .into_iter()
                .map(|filter| {
                    QueryFilter::new(
                        filter.field,
                        filter.operator,
                        filter.value.unwrap_or(Value::Null),
                    )
                })
                .collect()
        };
        Ok(CrudRequest {
            parsed: ParsedRequestParams {
                fields: parsed.fields,
                params_filter: legacy_filters(parsed.paramsFilter),
                filter: legacy_filters(parsed.filter),
                or: legacy_filters(parsed.or),
                join: parsed.join.into_iter().map(|join| join.field).collect(),
                sort: parsed
                    .sort
                    .into_iter()
                    .map(|sort| QuerySort {
                        field: sort.field,
                        order: match sort.order {
                            crud_request::QuerySortOperator::ASC => QuerySortOrder::Asc,
                            crud_request::QuerySortOperator::DESC => QuerySortOrder::Desc,
                        },
                    })
                    .collect(),
                limit: parsed.limit.map(|value| value as usize),
                offset: parsed.offset.map(|value| value as usize),
                page: parsed.page.map(|value| value as usize),
                cache: parsed.cache.map(|value| value != 0.0),
                include_deleted: parsed.includeDeleted.map(|value| value == 1.0),
                search: parsed.search,
            },
            options: request.options,
        })
    }

    pub fn prepare(
        query: &QueryMap,
        params: Option<&IndexMap<String, String>>,
        crud_options: &MergedCrudOptions,
        action: CrudActions,
        request_value: Option<&Value>,
    ) -> Result<PreparedCrudRequest, RequestQueryException> {
        let mut parser = crud_request::RequestQueryParser::with_options(query_parser_options());
        parser
            .parseQuery(
                query
                    .iter()
                    .map(|(name, values)| (name.clone(), values.clone().into()))
                    .collect(),
            )
            .map_err(|error| RequestQueryException::new(error.message))?;
        if let Some(params) = params {
            let configured = crud_options
                .params
                .iter()
                .map(|(name, option)| {
                    let type_ = match option.param_type {
                        Some(ParamOptionType::Number) => crud_request::ParamOptionType::Number,
                        Some(ParamOptionType::Uuid) => crud_request::ParamOptionType::Uuid,
                        _ => crud_request::ParamOptionType::String,
                    };
                    (
                        name.clone(),
                        crud_request::ParamOption {
                            field: Some(option.resolved_field(name).to_owned()),
                            type_: Some(type_),
                            primary: Some(option.primary),
                            disabled: Some(option.disabled),
                        },
                    )
                })
                .collect();
            parser
                .parseParams(
                    params
                        .iter()
                        .map(|(key, value)| (key.clone(), value.clone().into()))
                        .collect(),
                    configured,
                )
                .map_err(|error| RequestQueryException::new(error.message))?;
            for (name, option) in &crud_options.params {
                if let Some(values) = &option.enum_values
                    && let Some(parsed) = parser
                        .paramsFilter
                        .iter()
                        .find(|filter| filter.field == option.resolved_field(name))
                    && !parsed
                        .value
                        .as_ref()
                        .is_some_and(|value| values.contains(value))
                {
                    return Err(RequestQueryException::new(format!(
                        "Invalid param {name}. Value outside allowed values"
                    )));
                }
            }
        }
        let mut parsed = parser.getParsed();
        for (name, value) in [
            ("limit", parsed.limit),
            ("offset", parsed.offset),
            ("page", parsed.page),
        ] {
            if value.is_some_and(|value| {
                value < 0.0 || value.fract() != 0.0 || value >= usize::MAX as f64
            }) {
                return Err(RequestQueryException::new(format!(
                    "Invalid {name}. Non-negative integer expected"
                )));
            }
        }
        let client_search = parsed.resolved_search();
        let conditions = match &crud_options.query.filter {
            Some(QueryFilterOption::Function(filter)) => {
                filter(client_search.as_ref(), action == CrudActions::ReadAll)
                    .into_iter()
                    .collect()
            }
            Some(QueryFilterOption::Filters(filters)) => filters_to_search(filters)
                .into_iter()
                .chain(client_search)
                .collect::<Vec<_>>(),
            Some(QueryFilterOption::Condition(condition)) => [condition.clone()]
                .into_iter()
                .chain(client_search)
                .collect(),
            None => client_search.into_iter().collect(),
        };

        let mut auth_parser = RequestQueryParser::create();
        let configured_auth = &crud_options.auth;
        if request_value.is_none()
            && (configured_auth.filter.is_some()
                || configured_auth.or.is_some()
                || configured_auth.persist.is_some())
        {
            return Err(RequestQueryException::new(
                "CRUD authorization requires a request context",
            ));
        }
        let auth = request_value
            .map(|req| Self::get_auth(&mut auth_parser, crud_options, req))
            .unwrap_or_default();
        let mut conditions = conditions;
        conditions.extend(auth.filter);
        parsed.search = match auth.or {
            Some(alternative) if conditions.is_empty() => Some(alternative),
            Some(alternative) => Some(json!({ "$or": [alternative, { "$and": conditions }] })),
            None if conditions.is_empty() => None,
            None => Some(json!({ "$and": conditions })),
        };
        parsed.authPersist = auth_parser.auth_persist;
        parsed.classTransformOptions = auth_parser.class_transform_options;
        Ok(PreparedCrudRequest {
            parsed,
            options: crud_options.request_options(),
        })
    }

    pub fn get_crud_request(
        parser: &RequestQueryParser,
        crud_options: &MergedCrudOptions,
    ) -> CrudRequest {
        CrudRequest {
            parsed: parser.get_parsed(),
            options: crud_options.request_options(),
        }
    }

    pub fn get_search(
        parser: &mut RequestQueryParser,
        crud_options: &MergedCrudOptions,
        action: CrudActions,
        params: Option<&IndexMap<String, String>>,
    ) -> Vec<SCondition> {
        let params_search = Self::get_params_search(parser, crud_options, params);

        if let Some(QueryFilterOption::Function(func)) = &crud_options.query.filter {
            let filter = func(parser.search.as_ref(), action == CrudActions::ReadAll)
                .unwrap_or_else(|| json!({}));
            return params_search.into_iter().chain([filter]).collect();
        }

        let options_filter = match &crud_options.query.filter {
            Some(QueryFilterOption::Filters(filters)) => filters
                .iter()
                .map(RequestQueryParser::convert_filter_to_search)
                .collect::<Vec<_>>(),
            Some(QueryFilterOption::Condition(condition)) => vec![condition.clone()],
            Some(QueryFilterOption::Function(_)) | None => vec![json!({})],
        };

        let search = if let Some(search) = &parser.search {
            vec![search.clone()]
        } else if !parser.filter.is_empty() && !parser.or.is_empty() {
            if parser.filter.len() == 1 && parser.or.len() == 1 {
                vec![json!({
                    "$or": [
                        RequestQueryParser::convert_filter_to_search(&parser.filter[0]),
                        RequestQueryParser::convert_filter_to_search(&parser.or[0])
                    ]
                })]
            } else {
                vec![json!({
                    "$or": [
                        { "$and": filters_to_search(&parser.filter) },
                        { "$and": filters_to_search(&parser.or) }
                    ]
                })]
            }
        } else if !parser.filter.is_empty() {
            filters_to_search(&parser.filter)
        } else if parser.or.len() == 1 {
            vec![RequestQueryParser::convert_filter_to_search(&parser.or[0])]
        } else if !parser.or.is_empty() {
            vec![json!({ "$or": filters_to_search(&parser.or) })]
        } else {
            Vec::new()
        };

        params_search
            .into_iter()
            .chain(options_filter)
            .chain(search)
            .collect()
    }

    pub fn get_params_search(
        parser: &mut RequestQueryParser,
        crud_options: &MergedCrudOptions,
        params: Option<&IndexMap<String, String>>,
    ) -> Vec<SCondition> {
        if let Some(params) = params {
            parser.parse_params(params, &crud_options.params);
            parser
                .params_filter
                .iter()
                .map(RequestQueryParser::convert_filter_to_search)
                .collect()
        } else {
            Vec::new()
        }
    }

    pub fn get_auth(
        parser: &mut RequestQueryParser,
        crud_options: &MergedCrudOptions,
        req: &Value,
    ) -> AuthSearch {
        let user_or_request = crud_options
            .auth
            .property
            .as_ref()
            .and_then(|property| req.get(property))
            .unwrap_or(req);

        let mut auth = AuthSearch::default();
        if let Some(or) = &crud_options.auth.or {
            auth.or = or(user_or_request);
        }
        if auth.or.is_none()
            && let Some(filter) = &crud_options.auth.filter
        {
            auth.filter = filter(user_or_request).or_else(|| Some(json!({})));
        }
        if let Some(persist) = &crud_options.auth.persist {
            parser.set_auth_persist(persist(user_or_request));
        }

        let mut class_transform_options = serde_json::Map::new();
        if let Some(callback) = &crud_options.auth.class_transform_options
            && let Value::Object(map) = callback(user_or_request)
        {
            class_transform_options.extend(map);
        }
        if let Some(groups) = &crud_options.auth.groups {
            class_transform_options.insert(
                "groups".into(),
                Value::Array(
                    groups(user_or_request)
                        .into_iter()
                        .map(Value::String)
                        .collect(),
                ),
            );
        }
        if !class_transform_options.is_empty() {
            parser.set_class_transform_options(Value::Object(class_transform_options));
        }

        auth
    }
}

#[derive(Debug, Clone, Default)]
pub struct AuthSearch {
    pub filter: Option<SCondition>,
    pub or: Option<SCondition>,
}

fn filters_to_search(filters: &[QueryFilter]) -> Vec<SCondition> {
    filters
        .iter()
        .map(RequestQueryParser::convert_filter_to_search)
        .collect()
}

fn query_parser_options() -> crud_request::RequestQueryBuilderOptions {
    let config = crate::module::RequestQueryBuilder::get_options();
    let mut names = crud_request::ParamNamesMap::default();
    for (key, target) in [
        ("fields", &mut names.fields),
        ("search", &mut names.search),
        ("filter", &mut names.filter),
        ("or", &mut names.or),
        ("join", &mut names.join),
        ("sort", &mut names.sort),
        ("limit", &mut names.limit),
        ("offset", &mut names.offset),
        ("page", &mut names.page),
        ("cache", &mut names.cache),
        ("includeDeleted", &mut names.includeDeleted),
    ] {
        if let Some(name) = config.param_names_map.get(key) {
            *target = match name {
                QueryParamName::One(name) => crud_request::ParamName::Single(name.clone()),
                QueryParamName::Many(names) => crud_request::ParamName::Aliases(names.clone()),
            };
        }
    }
    crud_request::RequestQueryBuilderOptions {
        delim: config.delim,
        delimStr: config.delim_str,
        paramNamesMap: names,
    }
}
