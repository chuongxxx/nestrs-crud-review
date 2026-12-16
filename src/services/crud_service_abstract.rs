//! Source: src/services/crud-service.abstract.ts.

use crate::interfaces::{
    CreateManyDto, CrudRequest, CrudRequestOptions, GetManyDefaultResponse, ParsedRequestParams,
    QueryOptions,
};

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum CrudServiceError {
    #[error("bad request: {0}")]
    BadRequest(String),
    #[error("{0} not found")]
    NotFound(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GetManyResult<T> {
    Page(GetManyDefaultResponse<T>),
    List(Vec<T>),
}

#[allow(async_fn_in_trait)]
pub trait CrudService<T> {
    fn throw_bad_request_exception(msg: impl ToString) -> CrudServiceError {
        CrudServiceError::BadRequest(msg.to_string())
    }

    fn throw_not_found_exception(name: impl ToString) -> CrudServiceError {
        CrudServiceError::NotFound(name.to_string())
    }

    fn create_page_info(
        data: Vec<T>,
        total: usize,
        limit: usize,
        offset: usize,
    ) -> GetManyDefaultResponse<T> {
        let count = data.len();
        GetManyDefaultResponse {
            data,
            count,
            total,
            page: if limit > 0 { offset / limit + 1 } else { 1 },
            page_count: if limit > 0 && total > 0 {
                total.div_ceil(limit)
            } else {
                1
            },
        }
    }

    fn decide_pagination(parsed: &ParsedRequestParams, options: &CrudRequestOptions) -> bool {
        options.query.always_paginate
            || ((parsed.page.is_some() || parsed.offset.is_some())
                && Self::get_take(parsed, &options.query).is_some())
    }

    fn get_take(query: &ParsedRequestParams, options: &QueryOptions) -> Option<usize> {
        if let Some(limit) = query.limit {
            return Some(options.max_limit.map(|max| limit.min(max)).unwrap_or(limit));
        }
        if let Some(limit) = options.limit {
            return Some(options.max_limit.map(|max| limit.min(max)).unwrap_or(limit));
        }
        options.max_limit
    }

    fn get_skip(query: &ParsedRequestParams, take: usize) -> Option<usize> {
        if let Some(page) = query.page
            && take > 0
        {
            return Some(take * page.saturating_sub(1));
        }
        query.offset
    }

    fn get_primary_params(options: &CrudRequestOptions) -> Vec<String> {
        options
            .params
            .iter()
            .filter(|(_, option)| option.primary)
            .map(|(name, option)| option.field.clone().unwrap_or_else(|| name.clone()))
            .collect()
    }

    async fn get_many(&self, req: CrudRequest) -> Result<GetManyResult<T>, CrudServiceError>;
    async fn get_one(&self, req: CrudRequest) -> Result<T, CrudServiceError>;
    async fn create_one(&self, req: CrudRequest, dto: T) -> Result<T, CrudServiceError>;
    async fn create_many(
        &self,
        req: CrudRequest,
        dto: CreateManyDto<T>,
    ) -> Result<Vec<T>, CrudServiceError>;
    async fn update_one(&self, req: CrudRequest, dto: T) -> Result<T, CrudServiceError>;
    async fn replace_one(&self, req: CrudRequest, dto: T) -> Result<T, CrudServiceError>;
    async fn delete_one(&self, req: CrudRequest) -> Result<Option<T>, CrudServiceError>;
    async fn recover_one(&self, req: CrudRequest) -> Result<Option<T>, CrudServiceError>;
}
