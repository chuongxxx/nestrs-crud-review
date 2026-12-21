//! Source: src/crud/crud-routes.factory.ts.

use indexmap::IndexMap;

use crate::crud::{R, SerializeHelper, Swagger, Validation};
use crate::enums::{CrudActions, CrudValidationGroups};
use crate::interfaces::{
    BaseRoute, CrudOptions, MergedCrudOptions, ParamsOptions, RequestMethod, SerializeTarget,
};
use crate::module::{
    CrudConfigService, ensure_default_primary_param, merge_query_options, merge_routes_options,
    merge_serialize_options,
};
use crate::types::BaseRouteName;

#[derive(Debug, Clone)]
pub struct CrudRoutesFactory {
    pub target: String,
    pub options: MergedCrudOptions,
    pub swagger_models: IndexMap<String, String>,
    pub routes_schema: Vec<BaseRoute>,
}

impl CrudRoutesFactory {
    pub fn new(target: impl Into<String>, options: CrudOptions) -> Self {
        Self::from_merged(target, options.into())
    }

    /// Builds routes from macro-generated options without dropping configured auth.
    pub fn from_merged(target: impl Into<String>, options: MergedCrudOptions) -> Self {
        let mut factory = Self {
            target: target.into(),
            options,
            swagger_models: IndexMap::new(),
            routes_schema: Self::get_routes_schema(),
        };
        factory.create();
        factory
    }

    pub fn create_for(target: impl Into<String>, options: CrudOptions) -> Self {
        Self::new(target, options)
    }

    pub fn model_name(&self) -> &str {
        &self.options.model.type_name
    }

    pub fn actions_map() -> IndexMap<BaseRouteName, CrudActions> {
        IndexMap::from([
            (BaseRouteName::GetManyBase, CrudActions::ReadAll),
            (BaseRouteName::GetOneBase, CrudActions::ReadOne),
            (BaseRouteName::CreateManyBase, CrudActions::CreateMany),
            (BaseRouteName::CreateOneBase, CrudActions::CreateOne),
            (BaseRouteName::UpdateOneBase, CrudActions::UpdateOne),
            (BaseRouteName::DeleteOneBase, CrudActions::DeleteOne),
            (BaseRouteName::ReplaceOneBase, CrudActions::ReplaceOne),
            (BaseRouteName::RecoverOneBase, CrudActions::RecoverOne),
        ])
    }

    pub fn get_routes_schema() -> Vec<BaseRoute> {
        vec![
            BaseRoute {
                name: BaseRouteName::GetOneBase,
                path: "/".into(),
                method: RequestMethod::Get,
                enable: false,
                override_route: false,
                with_params: true,
            },
            BaseRoute {
                name: BaseRouteName::GetManyBase,
                path: "/".into(),
                method: RequestMethod::Get,
                enable: false,
                override_route: false,
                with_params: false,
            },
            BaseRoute {
                name: BaseRouteName::CreateOneBase,
                path: "/".into(),
                method: RequestMethod::Post,
                enable: false,
                override_route: false,
                with_params: false,
            },
            BaseRoute {
                name: BaseRouteName::CreateManyBase,
                path: "/bulk".into(),
                method: RequestMethod::Post,
                enable: false,
                override_route: false,
                with_params: false,
            },
            BaseRoute {
                name: BaseRouteName::UpdateOneBase,
                path: "/".into(),
                method: RequestMethod::Patch,
                enable: false,
                override_route: false,
                with_params: true,
            },
            BaseRoute {
                name: BaseRouteName::ReplaceOneBase,
                path: "/".into(),
                method: RequestMethod::Put,
                enable: false,
                override_route: false,
                with_params: true,
            },
            BaseRoute {
                name: BaseRouteName::DeleteOneBase,
                path: "/".into(),
                method: RequestMethod::Delete,
                enable: false,
                override_route: false,
                with_params: true,
            },
            BaseRoute {
                name: BaseRouteName::RecoverOneBase,
                path: "/recover".into(),
                method: RequestMethod::Patch,
                enable: false,
                override_route: false,
                with_params: true,
            },
        ]
    }

    pub fn can_create_route(&self, name: BaseRouteName) -> bool {
        if name == BaseRouteName::RecoverOneBase && !self.options.query.soft_delete {
            return false;
        }
        if !self.options.routes.only.is_empty() {
            return self.options.routes.only.contains(&name);
        }
        if !self.options.routes.exclude.is_empty() {
            return !self.options.routes.exclude.contains(&name);
        }
        true
    }

    pub fn get_primary_params(&self) -> Vec<String> {
        primary_params(&self.options.params)
    }

    fn create(&mut self) {
        self.merge_options();
        self.set_response_models();
        self.create_routes();
        self.enable_routes();
    }

    fn merge_options(&mut self) {
        let config = CrudConfigService::config();

        if let Some(auth) = R::get_crud_auth_options(&self.target) {
            self.options.auth = auth;
        }
        if self.options.auth.property.is_none() {
            self.options.auth.property = config.auth.property;
        }
        if self.options.auth.groups.is_none() {
            self.options.auth.groups = config.auth.groups;
        }
        if self.options.auth.class_transform_options.is_none() {
            self.options.auth.class_transform_options = config.auth.class_transform_options;
        }

        let original_query = std::mem::take(&mut self.options.query);
        self.options.query = config.query;
        merge_query_options(&mut self.options.query, original_query);

        let original_routes = std::mem::take(&mut self.options.routes);
        self.options.routes = config.routes;
        merge_routes_options(&mut self.options.routes, original_routes);

        if self.options.params.is_empty() {
            self.options.params = config.params;
        }
        ensure_default_primary_param(&mut self.options.params);

        let original_serialize = std::mem::take(&mut self.options.serialize);
        self.options.serialize = config.serialize;
        merge_serialize_options(&mut self.options.serialize, original_serialize);

        let model_type = self.options.model.type_name.clone();
        set_default_type(&mut self.options.serialize.get, &model_type);
        // The synthetic Swagger name has no class-transformer metadata.
        if self.options.class_transform_options.is_some()
            || self.options.auth.class_transform_options.is_some()
            || self.options.auth.groups.is_some()
        {
            if self.options.serialize.get_many.is_none() {
                self.options.serialize.get_many = self.options.serialize.get.clone();
            }
        } else if self.options.serialize.get_many.is_none() {
            self.options.serialize.get_many = match &self.options.serialize.get {
                Some(SerializeTarget::Disabled) => Some(SerializeTarget::Disabled),
                Some(SerializeTarget::Type(name)) => Some(SerializeTarget::Type(
                    SerializeHelper::create_get_many_dto(name.clone(), &model_type).name,
                )),
                None => None,
            };
        } else if let Some(SerializeTarget::Type(name)) = &self.options.serialize.get_many {
            self.options.serialize.get_many = Some(SerializeTarget::Type(
                SerializeHelper::create_get_many_dto(name.clone(), &model_type).name,
            ));
        }
        set_default_type(&mut self.options.serialize.create, &model_type);
        set_default_type(&mut self.options.serialize.update, &model_type);
        set_default_type(&mut self.options.serialize.replace, &model_type);

        let delete_disabled = self
            .options
            .serialize
            .delete
            .as_ref()
            .map(SerializeTarget::is_disabled)
            .unwrap_or(false)
            || !self.options.routes.delete_one_base.return_deleted;
        self.options.serialize.delete = if delete_disabled {
            Some(SerializeTarget::Disabled)
        } else {
            self.options
                .serialize
                .delete
                .clone()
                .or(Some(SerializeTarget::Type(model_type)))
        };

        R::set_crud_options(self.options.clone(), self.target.clone());
    }

    fn set_response_models(&mut self) {
        let model = self.options.model.type_name.clone();
        let fallback_get = SerializeHelper::create_get_one_response_dto(&model).name;
        self.swagger_models.insert(
            "get".into(),
            self.options
                .serialize
                .get
                .as_ref()
                .and_then(SerializeTarget::type_name)
                .unwrap_or(&fallback_get)
                .to_owned(),
        );
        self.swagger_models.insert(
            "getMany".into(),
            self.options
                .serialize
                .get_many
                .as_ref()
                .and_then(SerializeTarget::type_name)
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    SerializeHelper::create_get_many_dto(
                        self.swagger_models.get("get").cloned().unwrap_or_default(),
                        &model,
                    )
                    .name
                }),
        );
        for key in [
            "create",
            "createMany",
            "update",
            "replace",
            "delete",
            "recover",
        ] {
            let value = match key {
                "create" => self.options.serialize.create.as_ref(),
                "createMany" => self.options.serialize.create_many.as_ref(),
                "update" => self.options.serialize.update.as_ref(),
                "replace" => self.options.serialize.replace.as_ref(),
                "delete" => self.options.serialize.delete.as_ref(),
                "recover" => self.options.serialize.recover.as_ref(),
                _ => None,
            };
            self.swagger_models.insert(
                key.into(),
                value
                    .and_then(SerializeTarget::type_name)
                    .unwrap_or(&model)
                    .to_owned(),
            );
        }
    }

    fn create_routes(&mut self) {
        let primary_params = self
            .get_primary_params()
            .into_iter()
            .filter(|param| {
                self.options
                    .params
                    .get(param)
                    .map(|option| !option.disabled)
                    .unwrap_or(true)
            })
            .collect::<Vec<_>>();

        let creatable = self
            .routes_schema
            .iter()
            .map(|route| (route.name, self.can_create_route(route.name)))
            .collect::<IndexMap<_, _>>();

        let mut enabled_names = Vec::new();
        for route in &mut self.routes_schema {
            if creatable.get(&route.name).copied().unwrap_or(false) {
                route.enable = true;
                enabled_names.push(route.name);
            }
            if route.with_params && !primary_params.is_empty() {
                let prefix = primary_params
                    .iter()
                    .map(|param| format!("/:{param}"))
                    .collect::<String>();
                route.path = if route.path == "/" {
                    primary_params
                        .iter()
                        .map(|param| format!("/:{param}"))
                        .collect::<String>()
                } else {
                    format!("{prefix}{}", route.path)
                };
            }
        }
        for name in enabled_names {
            self.set_base_route_meta(name);
        }
    }

    fn enable_routes(&self) {
        for route in &self.routes_schema {
            if route.enable && !route.override_route {
                R::set_route(route.clone(), &self.target, route.name.as_str());
            }
        }
    }

    fn set_base_route_meta(&self, name: BaseRouteName) {
        self.set_route_args(name);
        self.set_route_args_types(name);
        self.set_interceptors(name);
        self.set_action(name);
        self.set_swagger_operation(name);
        self.set_swagger_path_params(name);
        self.set_swagger_query_params(name);
        self.set_swagger_response_ok(name);
    }

    fn set_route_args(&self, name: BaseRouteName) {
        let mut args = R::set_parsed_request_arg(0);
        if matches!(
            name,
            BaseRouteName::CreateManyBase
                | BaseRouteName::CreateOneBase
                | BaseRouteName::UpdateOneBase
                | BaseRouteName::ReplaceOneBase
        ) {
            let action = name.route_action_key();
            let has_dto = self.options.dto.for_action(action).is_some();
            let group = if has_dto {
                None
            } else if matches!(
                name,
                BaseRouteName::UpdateOneBase | BaseRouteName::ReplaceOneBase
            ) {
                Some(CrudValidationGroups::Update)
            } else {
                Some(CrudValidationGroups::Create)
            };
            let validation = Validation::get_validation_pipe(
                &CrudOptions {
                    model: self.options.model.clone(),
                    dto: self.options.dto.clone(),
                    serialize: self.options.serialize.clone(),
                    query: self.options.query.clone(),
                    routes: self.options.routes.clone(),
                    routes_factory: self.options.routes_factory.clone(),
                    params: self.options.params.clone(),
                    validation: self.options.validation,
                    class_transform_options: self.options.class_transform_options.clone(),
                },
                group,
            );
            let pipes = validation
                .map(|pipe| pipe.groups.into_iter().map(str::to_owned).collect())
                .unwrap_or_default();
            args.extend(R::set_body_arg(1, pipes));
        }
        R::set_route_args(args, &self.target, name.as_str());
    }

    fn set_route_args_types(&self, name: BaseRouteName) {
        let types = if name == BaseRouteName::CreateManyBase {
            vec![
                "Object".into(),
                Validation::create_bulk_dto::<()>(&self.options).name,
            ]
        } else if matches!(
            name,
            BaseRouteName::CreateOneBase
                | BaseRouteName::UpdateOneBase
                | BaseRouteName::ReplaceOneBase
        ) {
            vec![
                "Object".into(),
                self.options
                    .dto
                    .for_action(name.route_action_key())
                    .unwrap_or(&self.options.model.type_name)
                    .to_owned(),
            ]
        } else {
            vec!["Object".into()]
        };
        R::set_route_args_types(types, &self.target, name.as_str());
    }

    fn set_interceptors(&self, name: BaseRouteName) {
        let mut interceptors = vec![
            "CrudRequestInterceptor".into(),
            "CrudResponseInterceptor".into(),
        ];
        interceptors.extend(self.options.routes.route(name).interceptors.clone());
        R::set_interceptors(interceptors, &self.target, name.as_str());
    }

    fn set_action(&self, name: BaseRouteName) {
        if let Some(action) = Self::actions_map().get(&name).copied() {
            R::set_action(action, &self.target, name.as_str());
        }
    }

    fn set_swagger_operation(&self, name: BaseRouteName) {
        let summary = Swagger::operations_map(self.model_name())
            .get(&name)
            .cloned()
            .unwrap_or_default();
        R::set(
            format!("swagger:operation:{}", name.as_str()),
            serde_json::json!({
                "summary": summary,
                "operationId": format!("{}{}{}", name.as_str(), self.target, self.model_name())
            }),
            format!("{}::{}", self.target, name.as_str()),
        );
    }

    fn set_swagger_path_params(&self, name: BaseRouteName) {
        let remove_primary = matches!(
            name,
            BaseRouteName::CreateManyBase
                | BaseRouteName::CreateOneBase
                | BaseRouteName::GetManyBase
        );
        let params = self
            .options
            .params
            .iter()
            .filter(|(_, option)| !option.disabled)
            .filter(|(_, option)| !(remove_primary && option.primary))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect::<ParamsOptions>();
        R::set(
            format!("swagger:pathParams:{}", name.as_str()),
            serde_json::Value::Array(Swagger::create_path_params_meta(&params)),
            format!("{}::{}", self.target, name.as_str()),
        );
    }

    fn set_swagger_query_params(&self, name: BaseRouteName) {
        R::set(
            format!("swagger:queryParams:{}", name.as_str()),
            serde_json::Value::Array(Swagger::create_query_params_meta(name, &self.options)),
            format!("{}::{}", self.target, name.as_str()),
        );
    }

    fn set_swagger_response_ok(&self, name: BaseRouteName) {
        R::set(
            format!("swagger:responseOk:{}", name.as_str()),
            Swagger::create_response_meta(name, &self.options, &self.swagger_models),
            format!("{}::{}", self.target, name.as_str()),
        );
    }
}

fn primary_params(params: &ParamsOptions) -> Vec<String> {
    params
        .iter()
        .filter(|(_, param)| param.primary)
        .map(|(name, _)| name.clone())
        .collect()
}

fn set_default_type(target: &mut Option<SerializeTarget>, model_type: &str) {
    if target.is_none() {
        *target = Some(SerializeTarget::Type(model_type.to_owned()));
    }
}
