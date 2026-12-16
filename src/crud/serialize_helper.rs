//! Source: src/crud/serialize.helper.ts.

use crate::interfaces::GetManyDefaultResponse;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResponseDtoRef {
    pub name: String,
    pub item_type: Option<String>,
}

pub struct SerializeHelper;

impl SerializeHelper {
    pub fn create_get_many_dto(
        dto: impl Into<String>,
        resource_name: impl AsRef<str>,
    ) -> ResponseDtoRef {
        let dto = dto.into();
        ResponseDtoRef {
            name: format!("GetMany{}ResponseDto", resource_name.as_ref()),
            item_type: Some(dto),
        }
    }

    pub fn create_get_one_response_dto(resource_name: impl AsRef<str>) -> ResponseDtoRef {
        ResponseDtoRef {
            name: format!("{}ResponseDto", resource_name.as_ref()),
            item_type: None,
        }
    }

    pub fn page<T>(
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
}
