//! Source: src/interfaces/crud-request.interface.ts and the required
//! `@app/crud-request` surface used by this package.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{CrudRequestOptions, ParamsOptions};

pub type SCondition = Value;
pub type QueryFields = Vec<String>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParamOptionType {
    String,
    Number,
    Boolean,
    Date,
    Uuid,
}

impl ParamOptionType {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::String => "string",
            Self::Number => "number",
            Self::Boolean => "boolean",
            Self::Date => "date",
            Self::Uuid => "uuid",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueryFilter {
    pub field: String,
    pub operator: String,
    #[serde(default)]
    pub value: Value,
}

impl QueryFilter {
    pub fn new(field: impl Into<String>, operator: impl Into<String>, value: Value) -> Self {
        Self {
            field: field.into(),
            operator: operator.into(),
            value,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuerySortOrder {
    #[serde(rename = "ASC")]
    Asc,
    #[serde(rename = "DESC")]
    Desc,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuerySort {
    pub field: String,
    pub order: QuerySortOrder,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ParsedRequestParams {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: QueryFields,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params_filter: Vec<QueryFilter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filter: Vec<QueryFilter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub or: Vec<QueryFilter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub join: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sort: Vec<QuerySort>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_deleted: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<SCondition>,
}

#[derive(Debug, Clone)]
pub struct CrudRequest {
    pub parsed: ParsedRequestParams,
    pub options: CrudRequestOptions,
}

pub type QueryMap = IndexMap<String, Vec<String>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryParamName {
    One(String),
    Many(Vec<String>),
}

impl QueryParamName {
    pub fn first(&self) -> Option<&str> {
        match self {
            Self::One(value) => Some(value),
            Self::Many(values) => values.first().map(String::as_str),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestQueryBuilderOptions {
    pub delim: String,
    pub delim_str: String,
    pub param_names_map: IndexMap<String, QueryParamName>,
}

impl Default for RequestQueryBuilderOptions {
    fn default() -> Self {
        let mut param_names_map = IndexMap::new();
        param_names_map.insert(
            "fields".into(),
            QueryParamName::Many(vec!["fields".into(), "select".into()]),
        );
        param_names_map.insert("search".into(), QueryParamName::One("s".into()));
        param_names_map.insert("filter".into(), QueryParamName::One("filter".into()));
        param_names_map.insert("or".into(), QueryParamName::One("or".into()));
        param_names_map.insert("join".into(), QueryParamName::One("join".into()));
        param_names_map.insert("sort".into(), QueryParamName::One("sort".into()));
        param_names_map.insert("limit".into(), QueryParamName::One("limit".into()));
        param_names_map.insert("offset".into(), QueryParamName::One("offset".into()));
        param_names_map.insert("page".into(), QueryParamName::One("page".into()));
        param_names_map.insert("cache".into(), QueryParamName::One("cache".into()));
        param_names_map.insert(
            "includeDeleted".into(),
            QueryParamName::One("includeDeleted".into()),
        );

        Self {
            delim: "||".into(),
            delim_str: ",".into(),
            param_names_map,
        }
    }
}

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
#[error("{message}")]
pub struct RequestQueryException {
    pub message: String,
}

impl RequestQueryException {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RequestQueryParser {
    pub options: RequestQueryBuilderOptions,
    pub fields: QueryFields,
    pub params_filter: Vec<QueryFilter>,
    pub filter: Vec<QueryFilter>,
    pub or: Vec<QueryFilter>,
    pub join: Vec<String>,
    pub sort: Vec<QuerySort>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
    pub page: Option<usize>,
    pub cache: Option<bool>,
    pub include_deleted: Option<bool>,
    pub search: Option<SCondition>,
    pub auth_persist: Option<Value>,
    pub class_transform_options: Option<Value>,
}

impl Default for RequestQueryParser {
    fn default() -> Self {
        Self::new(RequestQueryBuilderOptions::default())
    }
}

impl RequestQueryParser {
    pub fn create() -> Self {
        Self::new(crate::module::RequestQueryBuilder::get_options())
    }

    pub fn new(options: RequestQueryBuilderOptions) -> Self {
        Self {
            options,
            fields: Vec::new(),
            params_filter: Vec::new(),
            filter: Vec::new(),
            or: Vec::new(),
            join: Vec::new(),
            sort: Vec::new(),
            limit: None,
            offset: None,
            page: None,
            cache: None,
            include_deleted: None,
            search: None,
            auth_persist: None,
            class_transform_options: None,
        }
    }

    pub fn parse_query(&mut self, query: &QueryMap) -> Result<(), RequestQueryException> {
        self.fields = self.csv_values(query, "fields");
        self.join = self.csv_values(query, "join");
        self.filter = self.filter_values(query, "filter")?;
        self.or = self.filter_values(query, "or")?;
        self.sort = self.sort_values(query)?;
        self.limit = self.usize_value(query, "limit")?;
        self.offset = self.usize_value(query, "offset")?;
        self.page = self.usize_value(query, "page")?;
        self.cache = self.bool_value(query, "cache")?;
        self.include_deleted = self.bool_value(query, "includeDeleted")?;

        if let Some(search) = self.first_value(query, "search") {
            self.search = Some(
                serde_json::from_str(search).unwrap_or_else(|_| Value::String(search.to_owned())),
            );
        }

        Ok(())
    }

    pub fn parse_params(&mut self, params: &IndexMap<String, String>, options: &ParamsOptions) {
        self.params_filter.clear();
        for (name, option) in options {
            if option.disabled {
                continue;
            }
            if let Some(value) = params.get(name) {
                self.params_filter.push(QueryFilter::new(
                    option.resolved_field(name),
                    "$eq",
                    Value::String(value.clone()),
                ));
            }
        }
    }

    pub fn convert_filter_to_search(filter: &QueryFilter) -> SCondition {
        let mut operator = serde_json::Map::new();
        operator.insert(filter.operator.clone(), filter.value.clone());

        let mut field = serde_json::Map::new();
        field.insert(filter.field.clone(), Value::Object(operator));
        Value::Object(field)
    }

    pub fn set_auth_persist(&mut self, value: Value) {
        self.auth_persist = Some(value);
    }

    pub fn set_class_transform_options(&mut self, value: Value) {
        self.class_transform_options = Some(value);
    }

    pub fn get_parsed(&self) -> ParsedRequestParams {
        ParsedRequestParams {
            fields: self.fields.clone(),
            params_filter: self.params_filter.clone(),
            filter: self.filter.clone(),
            or: self.or.clone(),
            join: self.join.clone(),
            sort: self.sort.clone(),
            limit: self.limit,
            offset: self.offset,
            page: self.page,
            cache: self.cache,
            include_deleted: self.include_deleted,
            search: self.search.clone(),
        }
    }

    fn first_value<'a>(&self, query: &'a QueryMap, key: &str) -> Option<&'a str> {
        let name = self.options.param_name(key);
        query
            .get(name)
            .and_then(|values| values.first().map(String::as_str))
    }

    fn all_values<'a>(&self, query: &'a QueryMap, key: &str) -> Vec<&'a str> {
        let name = self.options.param_name(key);
        query
            .get(name)
            .map(|values| values.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }

    fn csv_values(&self, query: &QueryMap, key: &str) -> Vec<String> {
        self.all_values(query, key)
            .into_iter()
            .flat_map(|value| value.split(&self.options.delim_str))
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .collect()
    }

    fn filter_values(
        &self,
        query: &QueryMap,
        key: &str,
    ) -> Result<Vec<QueryFilter>, RequestQueryException> {
        self.all_values(query, key)
            .into_iter()
            .map(|value| self.parse_filter(value))
            .collect()
    }

    fn parse_filter(&self, value: &str) -> Result<QueryFilter, RequestQueryException> {
        let parts: Vec<&str> = value.split(&self.options.delim).collect();
        if parts.len() < 3 {
            return Err(RequestQueryException::new(format!(
                "Invalid query filter `{value}`"
            )));
        }

        Ok(QueryFilter::new(
            parts[0],
            parts[1],
            Value::String(parts[2..].join(&self.options.delim)),
        ))
    }

    fn sort_values(&self, query: &QueryMap) -> Result<Vec<QuerySort>, RequestQueryException> {
        self.all_values(query, "sort")
            .into_iter()
            .map(|value| {
                let mut parts = value.split(&self.options.delim_str);
                let field = parts.next().unwrap_or_default();
                let order = match parts.next().unwrap_or("ASC").to_ascii_uppercase().as_str() {
                    "ASC" => QuerySortOrder::Asc,
                    "DESC" => QuerySortOrder::Desc,
                    other => {
                        return Err(RequestQueryException::new(format!(
                            "Invalid sort order `{other}`"
                        )));
                    }
                };
                Ok(QuerySort {
                    field: field.to_owned(),
                    order,
                })
            })
            .collect()
    }

    fn usize_value(
        &self,
        query: &QueryMap,
        key: &str,
    ) -> Result<Option<usize>, RequestQueryException> {
        self.first_value(query, key)
            .map(|value| {
                value
                    .parse::<usize>()
                    .map_err(|_| RequestQueryException::new(format!("Invalid `{key}` value")))
            })
            .transpose()
    }

    fn bool_value(
        &self,
        query: &QueryMap,
        key: &str,
    ) -> Result<Option<bool>, RequestQueryException> {
        self.first_value(query, key)
            .map(|value| match value {
                "1" | "true" | "TRUE" => Ok(true),
                "0" | "false" | "FALSE" => Ok(false),
                _ => Err(RequestQueryException::new(format!("Invalid `{key}` value"))),
            })
            .transpose()
    }
}

impl RequestQueryBuilderOptions {
    pub fn param_name<'a>(&'a self, key: &'a str) -> &'a str {
        self.param_names_map
            .get(key)
            .and_then(QueryParamName::first)
            .unwrap_or(key)
    }
}
