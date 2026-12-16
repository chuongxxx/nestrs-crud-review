//! Source: src/decorators/crud-auth.decorator.ts.

use crate::crud::R;
use crate::interfaces::AuthOptions;

pub fn crud_auth(target: impl Into<String>, options: AuthOptions) {
    R::set_crud_auth_options(options, target);
}
