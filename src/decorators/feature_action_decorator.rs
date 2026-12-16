//! Source: src/decorators/feature-action.decorator.ts.

use serde_json::Value;

use crate::constants::{ACTION_NAME_METADATA, FEAUTURE_NAME_METADATA};
use crate::crud::R;

pub fn feature(target: impl Into<String>, name: impl Into<String>) {
    R::set(FEAUTURE_NAME_METADATA, Value::String(name.into()), target);
}

pub fn action(target: impl Into<String>, name: impl Into<String>) {
    R::set(ACTION_NAME_METADATA, Value::String(name.into()), target);
}

pub fn get_feature(target: &str) -> Option<String> {
    R::get(FEAUTURE_NAME_METADATA, target).and_then(|value| value.as_str().map(str::to_owned))
}

pub fn get_action(target: &str) -> Option<String> {
    R::get(ACTION_NAME_METADATA, target).and_then(|value| value.as_str().map(str::to_owned))
}
