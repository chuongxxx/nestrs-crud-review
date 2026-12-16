//! Source: src/interfaces/base-route.interface.ts.

use crate::types::BaseRouteName;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestMethod {
    Get,
    Post,
    Put,
    Delete,
    Patch,
}

impl RequestMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
            Self::Patch => "PATCH",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseRoute {
    pub name: BaseRouteName,
    pub path: String,
    pub method: RequestMethod,
    pub enable: bool,
    pub override_route: bool,
    pub with_params: bool,
}

impl BaseRoute {
    pub fn new(
        name: crate::types::BaseRouteName,
        path: impl Into<String>,
        method: RequestMethod,
        with_params: bool,
    ) -> Self {
        Self {
            name,
            path: path.into(),
            method,
            enable: false,
            override_route: false,
            with_params,
        }
    }
}
