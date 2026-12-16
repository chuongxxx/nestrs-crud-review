//! Source: src/interfaces/get-many-default-response.interface.ts.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GetManyDefaultResponse<T> {
    pub data: Vec<T>,
    pub count: usize,
    pub total: usize,
    pub page: usize,
    #[serde(rename = "pageCount")]
    pub page_count: usize,
}
