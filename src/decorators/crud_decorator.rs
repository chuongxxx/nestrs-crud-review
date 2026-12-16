//! Source: src/decorators/crud.decorator.ts.

use crate::crud::CrudRoutesFactory;
use crate::interfaces::CrudOptions;

pub fn crud(target: impl Into<String>, options: CrudOptions) -> CrudRoutesFactory {
    CrudRoutesFactory::new(target, options)
}
