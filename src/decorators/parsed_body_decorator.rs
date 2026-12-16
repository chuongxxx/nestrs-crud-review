//! Source: src/decorators/parsed-body.decorator.ts.

use crate::crud::R;

pub fn parsed_body(target: &str, handler: &str, index: usize) {
    R::set_parsed_body(index, target, handler);
}
