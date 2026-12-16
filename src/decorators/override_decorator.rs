//! Source: src/decorators/override.decorator.ts.

use crate::crud::R;
use crate::types::BaseRouteName;

pub fn override_route(target: &str, handler: &str, name: Option<BaseRouteName>) {
    if let Some(route) = name.or_else(|| handler_to_base_route(handler)) {
        R::set_override_route(route, target, handler);
    }
}

fn handler_to_base_route(handler: &str) -> Option<BaseRouteName> {
    // Infer the Nest name directly or by appending Base; Rust handlers may
    // also use snake_case. An unrelated name must never replace GetMany.
    let mut segments = handler.split('_');
    let first = segments.next()?;
    let mut inferred = first.to_owned();
    for segment in segments {
        let mut chars = segment.chars();
        inferred.extend(chars.next()?.to_uppercase());
        inferred.extend(chars);
    }
    inferred
        .parse()
        .or_else(|_| format!("{inferred}Base").parse())
        .ok()
}
