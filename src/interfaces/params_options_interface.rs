//! Source: src/interfaces/params-options.interface.ts.

use indexmap::IndexMap;
use serde_json::Value;

use super::ParamOptionType;

pub type ParamsOptions = IndexMap<String, ParamOption>;

#[derive(Debug, Clone, PartialEq)]
pub struct ParamOption {
    pub field: Option<String>,
    pub param_type: Option<ParamOptionType>,
    pub enum_values: Option<Vec<Value>>,
    pub primary: bool,
    pub disabled: bool,
}

impl Default for ParamOption {
    fn default() -> Self {
        Self {
            field: None,
            param_type: Some(ParamOptionType::String),
            enum_values: None,
            primary: false,
            disabled: false,
        }
    }
}

impl ParamOption {
    pub fn primary_number(field: impl Into<String>) -> Self {
        Self {
            field: Some(field.into()),
            param_type: Some(ParamOptionType::Number),
            primary: true,
            ..Self::default()
        }
    }

    pub fn resolved_field<'a>(&'a self, fallback: &'a str) -> &'a str {
        self.field.as_deref().unwrap_or(fallback)
    }
}
