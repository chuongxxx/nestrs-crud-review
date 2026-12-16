//! Source: src/decorators/parsed-request.decorator.ts.

use serde_json::Value;

use crate::constants::PARSED_CRUD_REQUEST_KEY;

pub fn parsed_request(request_like: &Value) -> Option<&Value> {
    request_like.get(PARSED_CRUD_REQUEST_KEY)
}
