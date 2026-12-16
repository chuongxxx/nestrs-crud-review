//! Source: src/exceptions/crud-http.exception.ts.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CrudHttpException {
    #[serde(skip)]
    pub status: u16,
    pub code: &'static str,
    pub key: &'static str,
    pub message: &'static str,
}

pub const fn create_crud_bad_request_exception() -> CrudHttpException {
    CrudHttpException {
        status: 400,
        code: "bad-request",
        key: "errors.common.badRequest",
        message: "Bad request",
    }
}

pub const fn create_crud_not_found_exception() -> CrudHttpException {
    CrudHttpException {
        status: 404,
        code: "not-found",
        key: "errors.common.notFound",
        message: "Resource not found",
    }
}
