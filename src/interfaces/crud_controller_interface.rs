//! Source: src/interfaces/crud-controller.interface.ts.
//!
//! The TypeScript interface describes controller method names. In Rust this is
//! represented as a marker trait plus constants for those base route names.

use crate::types::BaseRouteName;

pub trait CrudController<T> {
    type Service: ?Sized;

    fn service(&self) -> &Self::Service;
}

pub const CRUD_CONTROLLER_BASE_ROUTES: [BaseRouteName; 8] = BaseRouteName::ALL;
