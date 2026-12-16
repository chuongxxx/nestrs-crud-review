//! Source: src/decorators/override.decorator.ts.

use crate::crud::R;
use crate::types::BaseRouteName;

pub fn override_route(target: &str, handler: &str, name: Option<BaseRouteName>) {
    let route = name.unwrap_or_else(|| handler_to_base_route(handler));
    R::set_override_route(route, target, handler);
}

fn handler_to_base_route(handler: &str) -> BaseRouteName {
    let candidate = format!("{handler}Base");
    candidate.parse().unwrap_or(BaseRouteName::GetManyBase)
}
