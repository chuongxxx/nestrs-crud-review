//! Source: src/interfaces/auth-options.interface.ts.

use std::sync::Arc;

use serde_json::Value;

use super::SCondition;

pub type ClassTransformOptions = Value;
pub type ObjectLiteral = Value;
pub type RequestValueCallback<T> = Arc<dyn Fn(&Value) -> T + Send + Sync + 'static>;

#[derive(Clone, Default)]
pub struct AuthGlobalOptions {
    pub property: Option<String>,
    pub class_transform_options: Option<RequestValueCallback<ClassTransformOptions>>,
    pub groups: Option<RequestValueCallback<Vec<String>>>,
}

#[derive(Clone, Default)]
pub struct AuthOptions {
    pub property: Option<String>,
    pub class_transform_options: Option<RequestValueCallback<ClassTransformOptions>>,
    pub groups: Option<RequestValueCallback<Vec<String>>>,
    pub filter: Option<RequestValueCallback<Option<SCondition>>>,
    pub or: Option<RequestValueCallback<Option<SCondition>>>,
    pub persist: Option<RequestValueCallback<ObjectLiteral>>,
}

impl std::fmt::Debug for AuthGlobalOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthGlobalOptions")
            .field("property", &self.property)
            .field(
                "class_transform_options",
                &self.class_transform_options.as_ref().map(|_| "<callback>"),
            )
            .field("groups", &self.groups.as_ref().map(|_| "<callback>"))
            .finish()
    }
}

impl std::fmt::Debug for AuthOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthOptions")
            .field("property", &self.property)
            .field(
                "class_transform_options",
                &self.class_transform_options.as_ref().map(|_| "<callback>"),
            )
            .field("groups", &self.groups.as_ref().map(|_| "<callback>"))
            .field("filter", &self.filter.as_ref().map(|_| "<callback>"))
            .field("or", &self.or.as_ref().map(|_| "<callback>"))
            .field("persist", &self.persist.as_ref().map(|_| "<callback>"))
            .finish()
    }
}
