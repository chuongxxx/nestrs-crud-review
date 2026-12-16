//! Source: src/interceptors/crud-base.interceptor.ts.

use crate::crud::R;
use crate::enums::CrudActions;
use crate::interfaces::MergedCrudOptions;

#[derive(Debug, Clone)]
pub struct CrudInfo {
    pub ctrl_options: Option<MergedCrudOptions>,
    pub crud_options: MergedCrudOptions,
    pub action: CrudActions,
}

pub struct CrudBaseInterceptor;

impl CrudBaseInterceptor {
    pub fn get_crud_info(
        target: &str,
        handler: &str,
        fallback: MergedCrudOptions,
        fallback_action: CrudActions,
    ) -> CrudInfo {
        let ctrl_options = R::get_crud_options(target);
        let action = R::get_action(target, handler).unwrap_or(fallback_action);
        let crud_options = ctrl_options.clone().unwrap_or(fallback);

        CrudInfo {
            ctrl_options,
            crud_options,
            action,
        }
    }
}
