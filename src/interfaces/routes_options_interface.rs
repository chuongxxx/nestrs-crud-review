//! Source: src/interfaces/routes-options.interface.ts.

use crate::types::BaseRouteName;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoutesOptions {
    pub exclude: Vec<BaseRouteName>,
    pub only: Vec<BaseRouteName>,
    pub get_many_base: GetManyRouteOptions,
    pub get_one_base: GetOneRouteOptions,
    pub create_one_base: CreateOneRouteOptions,
    pub create_many_base: CreateManyRouteOptions,
    pub update_one_base: UpdateOneRouteOptions,
    pub replace_one_base: ReplaceOneRouteOptions,
    pub delete_one_base: DeleteOneRouteOptions,
    pub recover_one_base: RecoverOneRouteOptions,
}

impl RoutesOptions {
    pub fn route(&self, name: BaseRouteName) -> &BaseRouteOptions {
        match name {
            BaseRouteName::GetManyBase => &self.get_many_base.base,
            BaseRouteName::GetOneBase => &self.get_one_base.base,
            BaseRouteName::CreateOneBase => &self.create_one_base.base,
            BaseRouteName::CreateManyBase => &self.create_many_base.base,
            BaseRouteName::UpdateOneBase => &self.update_one_base.base,
            BaseRouteName::ReplaceOneBase => &self.replace_one_base.base,
            BaseRouteName::DeleteOneBase => &self.delete_one_base.base,
            BaseRouteName::RecoverOneBase => &self.recover_one_base.base,
        }
    }

    pub fn route_mut(&mut self, name: BaseRouteName) -> &mut BaseRouteOptions {
        match name {
            BaseRouteName::GetManyBase => &mut self.get_many_base.base,
            BaseRouteName::GetOneBase => &mut self.get_one_base.base,
            BaseRouteName::CreateOneBase => &mut self.create_one_base.base,
            BaseRouteName::CreateManyBase => &mut self.create_many_base.base,
            BaseRouteName::UpdateOneBase => &mut self.update_one_base.base,
            BaseRouteName::ReplaceOneBase => &mut self.replace_one_base.base,
            BaseRouteName::DeleteOneBase => &mut self.delete_one_base.base,
            BaseRouteName::RecoverOneBase => &mut self.recover_one_base.base,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BaseRouteOptions {
    pub interceptors: Vec<String>,
    pub decorators: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetManyRouteOptions {
    pub base: BaseRouteOptions,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetOneRouteOptions {
    pub base: BaseRouteOptions,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateOneRouteOptions {
    pub base: BaseRouteOptions,
    pub return_shallow: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateManyRouteOptions {
    pub base: BaseRouteOptions,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReplaceOneRouteOptions {
    pub base: BaseRouteOptions,
    pub allow_params_override: bool,
    pub return_shallow: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateOneRouteOptions {
    pub base: BaseRouteOptions,
    pub allow_params_override: bool,
    pub return_shallow: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteOneRouteOptions {
    pub base: BaseRouteOptions,
    pub return_deleted: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecoverOneRouteOptions {
    pub base: BaseRouteOptions,
    pub return_recovered: bool,
}
