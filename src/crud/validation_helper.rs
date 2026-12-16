//! Source: src/crud/validation.helper.ts.

use crate::enums::CrudValidationGroups;
use crate::interfaces::{CreateManyDto, CrudOptions, MergedCrudOptions};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationPipe {
    pub groups: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkDtoRef {
    pub name: String,
    pub model: String,
    pub groups: Vec<&'static str>,
    pub always: bool,
}

pub struct Validation;

impl Validation {
    pub fn get_validation_pipe(
        options: &CrudOptions,
        group: Option<CrudValidationGroups>,
    ) -> Option<ValidationPipe> {
        if matches!(options.validation, Some(false)) {
            return None;
        }

        Some(ValidationPipe {
            groups: group.map(|group| vec![group.as_str()]).unwrap_or_default(),
        })
    }

    pub fn create_bulk_dto<T>(options: &MergedCrudOptions) -> BulkDtoRef {
        let has_dto = options.dto.create.is_some();
        BulkDtoRef {
            name: format!("CreateMany{}Dto", options.model.type_name),
            model: options
                .dto
                .create
                .clone()
                .unwrap_or_else(|| options.model.type_name.clone()),
            groups: if has_dto {
                Vec::new()
            } else {
                vec![CrudValidationGroups::Create.as_str()]
            },
            always: has_dto,
        }
    }

    pub fn bulk<T>(bulk: Vec<T>) -> CreateManyDto<T> {
        CreateManyDto { bulk }
    }
}
