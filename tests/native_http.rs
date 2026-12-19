#![cfg(feature = "native-http")]

use std::sync::{Arc, Mutex};

use crud::{
    BaseRouteName, CrudActions, CrudOptions, CrudRoutesFactory, MergedCrudOptions, ModelOptions,
    ParamOption,
};
use nest_common::{
    HttpRequest, HttpResponse, HttpValue, RouteFailure, contracts::json_value::to_json,
};
use nest_core::injector::instance_wrapper::ContextId;
use serde_json::json;

#[tokio::test]
async fn generated_core_routes_parse_requests_and_preserve_http_errors() {
    let mut options = CrudOptions::new(ModelOptions::new("Item"));
    options
        .params
        .insert("id".to_owned(), ParamOption::primary_number("item_id"));
    options.routes.only = vec![
        BaseRouteName::GetOneBase,
        BaseRouteName::CreateManyBase,
        BaseRouteName::DeleteOneBase,
    ];
    let mut options: MergedCrudOptions = options.into();
    options.auth.persist = Some(Arc::new(|actor| json!({ "tenant": actor["tenant"] })));
    let factory = CrudRoutesFactory::from_merged("CrudHttpItem", options);
    let routes = factory.native_routes(
        |action, prepared, body| async move {
            assert_eq!(prepared.parsed.authPersist, Some(json!({ "tenant": 5 })));
            match action {
                CrudActions::ReadOne => Ok(json!({ "id": prepared.parsed.paramsFilter[0].value })),
                CrudActions::CreateMany => Ok(body),
                _ => Ok(serde_json::Value::Null),
            }
        },
        |request| {
            request
                .extensions
                .get::<i32>()
                .map(|tenant| json!({"tenant": *tenant}))
        },
    );
    assert_eq!(routes.len(), 3);
    let get = routes
        .iter()
        .find(|route| route.requestMethod == "GET")
        .unwrap();
    assert_eq!(get.path, vec!["/:id"]);
    let post = routes
        .iter()
        .find(|route| route.requestMethod == "POST")
        .unwrap();
    assert_eq!(post.path, vec!["/bulk"]);
    assert_eq!(post.targetCallback.status, Some(201));
    let delete = routes
        .iter()
        .find(|route| route.requestMethod == "DELETE")
        .unwrap();
    assert_eq!(delete.targetCallback.status, Some(204));

    let mut request = HttpRequest::new("GET", "/42");
    request
        .params
        .insert("id".to_owned(), HttpValue::String("42".to_owned()));
    request.extensions.insert(5_i32);
    let response = Arc::new(Mutex::new(HttpResponse::default()));
    let output = (get.targetCallback.handler)(
        Arc::new(request.clone()),
        response.clone(),
        ContextId::new(),
        Vec::new(),
    )
    .await
    .unwrap();
    let value = output.as_ref().downcast_ref::<HttpValue>().unwrap();
    assert_eq!(to_json(value).unwrap(), json!({"id":42}));

    request
        .params
        .insert("id".to_owned(), HttpValue::String("bad".to_owned()));
    let output =
        (get.targetCallback.handler)(Arc::new(request), response, ContextId::new(), Vec::new())
            .await
            .unwrap();
    let error = output.as_ref().downcast_ref::<RouteFailure>().unwrap();
    assert_eq!(error.0.status(), 400);
}

#[tokio::test]
async fn native_override_reuses_the_base_verb_path_and_parsed_request() {
    let name = "NativeOverrideProbe";
    crud::override_route(name, "custom_get", Some(BaseRouteName::GetOneBase));
    let mut options = CrudOptions::new(ModelOptions::new("Item"));
    options.routes.only = vec![BaseRouteName::GetOneBase];
    let factory = CrudRoutesFactory::new(name, options);
    let base = |_, _, _| async { panic!("the base callback must not run") };
    assert!(
        factory
            .native_routes_with_overrides(base, |_| None, |_, _| None)
            .is_err()
    );
    let routes = factory
        .native_routes_with_overrides(
            base,
            |_| None,
            |handler, route| {
                assert_eq!(handler, "custom_get");
                assert_eq!(route, BaseRouteName::GetOneBase);
                Some(Arc::new(|prepared, _| {
                    Box::pin(
                        async move { Ok(json!({"custom":prepared.parsed.paramsFilter[0].value})) },
                    )
                }))
            },
        )
        .unwrap();
    assert_eq!(routes.len(), 1);
    let route = &routes[0];
    assert_eq!(route.requestMethod, "GET");
    assert_eq!(route.path, vec!["/:id"]);
    assert_eq!(route.methodName, "custom_get");
    assert_eq!(route.targetCallback.status, Some(200));
    let mut request = HttpRequest::new("GET", "/42");
    request
        .params
        .insert("id".into(), HttpValue::String("42".into()));
    let output = (route.targetCallback.handler)(
        Arc::new(request),
        Arc::new(Mutex::new(HttpResponse::default())),
        ContextId::new(),
        Vec::new(),
    )
    .await
    .unwrap();
    assert_eq!(
        to_json(output.downcast_ref::<HttpValue>().unwrap()).unwrap(),
        json!({"custom":42})
    );
    crud::override_route(name, "duplicate", Some(BaseRouteName::GetOneBase));
    assert!(
        factory
            .native_routes_with_overrides(
                base,
                |_| None,
                |_, _| { Some(Arc::new(|_, _| Box::pin(async { Ok(json!(null)) }))) }
            )
            .is_err()
    );
}

#[tokio::test]
async fn high_level_native_registration_uses_fallback_only_for_manual_handlers() {
    use crud::{NativeCrudController, NativeCrudOverride};

    struct HeadlessController;
    impl NativeCrudController for HeadlessController {
        fn register_native_crud_routes() {
            let target = std::any::type_name::<Self>();
            crud::override_route(target, "typed", Some(BaseRouteName::GetOneBase));
            crud::override_route(target, "manual", Some(BaseRouteName::CreateOneBase));
            crud::override_route(target, "disabled", Some(BaseRouteName::DeleteOneBase));
        }

        fn bind_native_crud_override(self: Arc<Self>, handler: &str) -> Option<NativeCrudOverride> {
            (handler == "typed").then(|| {
                let callback: NativeCrudOverride = Arc::new(|request, _| {
                    Box::pin(async move { Ok(json!({"id":request.parsed.paramsFilter[0].value})) })
                });
                callback
            })
        }
    }

    let mut options = CrudOptions::new(ModelOptions::new("Item"));
    options
        .params
        .insert("id".into(), ParamOption::primary_number("id"));
    options.routes.only = vec![BaseRouteName::GetOneBase, BaseRouteName::CreateOneBase];
    let options: MergedCrudOptions = options.into();
    let base =
        |_, _, _| async { panic!("registered overrides must not fall back to the base handler") };
    let err = CrudRoutesFactory::native_routes_for(
        options.clone(),
        Arc::new(HeadlessController),
        base,
        |_| None,
    )
    .err()
    .expect("unbound manual override must fail");
    assert!(err.contains("Missing native CRUD override binding: manual"));
    let mut fallbacks = Vec::new();
    let routes = CrudRoutesFactory::native_routes_for_with_fallback(
        options,
        Arc::new(HeadlessController),
        base,
        |_| None,
        |handler, route| {
            fallbacks.push(handler.to_owned());
            assert_eq!(route, BaseRouteName::CreateOneBase);
            Some(Arc::new(|_, body| Box::pin(async move { Ok(body) })))
        },
    )
    .unwrap();
    assert_eq!(fallbacks, ["manual"]);
    assert_eq!(routes.len(), 2);
    let read = routes.iter().find(|r| r.methodName == "typed").unwrap();
    assert_eq!(read.path, vec!["/:id"]);
    let mut request = HttpRequest::new("GET", "/17");
    request
        .params
        .insert("id".into(), HttpValue::String("17".into()));
    let output = (read.targetCallback.handler)(
        Arc::new(request),
        Arc::new(Mutex::new(HttpResponse::default())),
        ContextId::new(),
        Vec::new(),
    )
    .await
    .unwrap();
    assert_eq!(
        to_json(output.downcast_ref::<HttpValue>().unwrap()).unwrap(),
        json!({"id":17})
    );
}

mod controller_resource {
    use std::sync::Arc;

    use crud::{
        BaseRouteName, Crud, CrudActions, CrudHttpException, CrudRoutes, MergedCrudOptions,
        NativeCrudResource, PreparedCrudRequest,
    };
    use nest_common::{
        HttpRequest, HttpResponse, HttpValue,
        contracts::{
            guard::Guard,
            json_value::{from_json, to_json},
        },
    };
    use nest_core::{Controller, Injectable, Module, NestFactory, NestFactoryOptions};
    use serde::Deserialize;
    use serde_json::{Value, json};

    struct FixtureAdmission(&'static str);
    struct GuardActor(&'static str);

    fn admission_guard() -> Guard {
        Arc::new(|context| {
            Box::pin(async move {
                assert_eq!(
                    context.getClass(),
                    Some(std::any::TypeId::of::<ItemsController>())
                );
                let request = context
                    .switchToHttp()
                    .request()
                    .expect("HTTP guard context");
                let Some(admission) = request.extensions.get::<FixtureAdmission>() else {
                    return Ok(false);
                };
                request.extensions.insert(GuardActor(admission.0));
                Ok(true)
            })
        })
    }

    fn auth_context(request: &HttpRequest) -> Option<Value> {
        request
            .extensions
            .get::<GuardActor>()
            .map(|actor| json!({"tenant": actor.0}))
    }

    struct FixtureService(&'static str);
    #[Injectable]
    impl FixtureService {
        #[Inject]
        fn new() -> Self {
            Self("from-di")
        }
    }

    struct ExampleModel;
    #[derive(Deserialize)]
    struct CreateItem {
        name: String,
    }

    #[Crud(model = ExampleModel, limit = 10)]
    struct ItemsController {
        service: Arc<FixtureService>,
        request: Arc<HttpRequest>,
    }

    #[Controller(
        path = "fixture-items",
        scope = REQUEST,
        guards = [admission_guard()],
        crud = NativeCrudResource::new(ItemsController::options, ItemsController::dispatch_base)
            .with_auth_context(auth_context)
    )]
    impl ItemsController {
        #[Inject]
        fn new(
            #[Inject("REQUEST")] request: Arc<HttpRequest>,
            service: Arc<FixtureService>,
        ) -> Self {
            Self { service, request }
        }
    }

    #[CrudRoutes(native)]
    impl ItemsController {
        #[Override("createOneBase")]
        async fn create_item(
            &self,
            #[ParsedRequest] request: PreparedCrudRequest,
            #[ParsedBody] body: CreateItem,
        ) -> Result<Value, CrudHttpException> {
            let actor = self
                .request
                .extensions
                .get::<GuardActor>()
                .expect("same request");
            assert_eq!(request.parsed.authPersist, Some(json!({"tenant": actor.0})));
            Ok(json!({"name": body.name, "tenant": actor.0, "service": self.service.0}))
        }
    }

    impl ItemsController {
        fn options() -> MergedCrudOptions {
            let mut options = Self::crud_options();
            options.routes.only = vec![BaseRouteName::GetManyBase, BaseRouteName::CreateOneBase];
            options.auth.persist = Some(Arc::new(|actor| json!({"tenant": actor["tenant"]})));
            options
        }

        async fn dispatch_base(
            self: Arc<Self>,
            action: CrudActions,
            request: PreparedCrudRequest,
            _body: Value,
        ) -> Result<Value, CrudHttpException> {
            assert_eq!(action, CrudActions::ReadAll);
            let actor = self
                .request
                .extensions
                .get::<GuardActor>()
                .expect("same request");
            assert_eq!(request.parsed.authPersist, Some(json!({"tenant": actor.0})));
            Ok(json!({"limit": request.parsed.limit, "tenant": actor.0, "service": self.service.0}))
        }
    }

    #[Module(providers = [FixtureService], controllers = [ItemsController])]
    #[derive(Default)]
    struct FixtureModule;

    fn body(response: &HttpResponse) -> Value {
        to_json(
            response
                .body
                .as_ref()
                .unwrap()
                .downcast_ref::<HttpValue>()
                .unwrap(),
        )
        .unwrap()
    }

    #[tokio::test]
    async fn public_macros_share_request_di_class_guards_and_existing_crud_pipeline() {
        let app = NestFactory::create(
            FixtureModule,
            NestFactoryOptions::embedded(),
            Arc::new(nest_core::adapters::MemoryHttpAdapter),
        )
        .await
        .unwrap();

        let mut list = HttpRequest::new("GET", "/fixture-items");
        list.query
            .insert("limit".into(), HttpValue::String("3".into()));
        list.extensions.insert(FixtureAdmission("org-list"));
        let listed = app.dispatch(list).await.unwrap();
        assert_eq!(listed.status, Some(200));
        assert_eq!(
            body(&listed),
            json!({"limit": 3, "tenant": "org-list", "service": "from-di"})
        );

        let mut create = HttpRequest::new("POST", "/fixture-items");
        create.extensions.insert(FixtureAdmission("org-create"));
        create.body = from_json(json!({"name": "Sample"})).unwrap();
        let created = app.dispatch(create).await.unwrap();
        assert_eq!(created.status, Some(201));
        assert_eq!(
            body(&created),
            json!({"name": "Sample", "tenant": "org-create", "service": "from-di"})
        );

        let disabled = app
            .dispatch(HttpRequest::new("POST", "/fixture-items/bulk"))
            .await
            .unwrap();
        assert_eq!(disabled.status, Some(404));
        app.close().await.unwrap();
    }
}

mod service_resource {
    use std::sync::Arc;
    use crud::{
        BaseRouteName, Crud, CrudController, CrudHttpException, CrudRoutes,
        CreateManyDto, MergedCrudOptions, NativeCrudAuthContext, NativeCrudService,
        ParamOption, ParamOptionType, PreparedCrudRequest, native_crud_service_resource,
    };
    use nest_common::{HttpRequest, HttpValue, contracts::json_value::{from_json, to_json}};
    use nest_core::{Controller, Injectable, Module, NestFactory, NestFactoryOptions};
    use serde_json::{Value, json};

    struct Item;
    struct Service;
    #[Injectable]
    impl Service {
        #[Inject]
        fn new() -> Self { Self }
    }

    impl NativeCrudService for Service {
        async fn get_many(&self, req: PreparedCrudRequest) -> Result<Value, CrudHttpException> {
            Ok(json!({"params":req.parsed.paramsFilter[0].value,
                "auth":req.parsed.authPersist, "limit":req.parsed.limit}))
        }
        async fn get_one(&self, req: PreparedCrudRequest) -> Result<Value, CrudHttpException> {
            Ok(json!({"id":req.parsed.paramsFilter[1].value}))
        }
        async fn create_one(&self, _: PreparedCrudRequest, body: Value) -> Result<Value, CrudHttpException> {
            Ok(body)
        }
        async fn create_many(&self, _: PreparedCrudRequest, body: CreateManyDto<Value>) -> Result<Value, CrudHttpException> {
            Ok(json!(body.bulk))
        }
        async fn update_one(&self, _: PreparedCrudRequest, body: Value) -> Result<Value, CrudHttpException> {
            Ok(body)
        }
        async fn replace_one(&self, _: PreparedCrudRequest, body: Value) -> Result<Value, CrudHttpException> {
            Ok(body)
        }
        async fn delete_one(&self, _: PreparedCrudRequest) -> Result<Value, CrudHttpException> {
            Ok(Value::Null)
        }
        async fn recover_one(&self, _: PreparedCrudRequest) -> Result<Value, CrudHttpException> {
            Ok(Value::Null)
        }
    }

    #[Crud(model = Item)]
    struct ItemsController { service: Arc<Service> }

    impl CrudController<Item> for ItemsController {
        type Service = Service;
        fn service(&self) -> &Service { &self.service }
    }

    #[Controller(
        path = "companies/:companyId/items",
        crud = native_crud_service_resource::<ItemsController, Item>(ItemsController::options)
    )]
    impl ItemsController {
        #[Inject]
        fn new(service: Arc<Service>) -> Self { Self { service } }
    }

    #[CrudRoutes(native)]
    impl ItemsController {}

    impl ItemsController {
        fn options() -> MergedCrudOptions {
            let mut options = Self::crud_options();
            options.params.insert("companyId".into(), ParamOption {
                field: Some("company_id".into()),
                param_type: Some(ParamOptionType::Number),
                primary: false,
                ..Default::default()
            });
            options.params.insert("id".into(), ParamOption::primary_number("id"));
            options.routes.only = vec![BaseRouteName::GetManyBase, BaseRouteName::GetOneBase,
                BaseRouteName::CreateOneBase, BaseRouteName::CreateManyBase, BaseRouteName::UpdateOneBase];
            options.auth.persist = Some(Arc::new(|actor| json!({"tenant":actor["tenant"]})));
            options
        }
    }

    #[Module(providers = [Service], controllers = [ItemsController])]
    #[derive(Default)]
    struct ServiceModule;

    fn trusted_request(method: &str, path: &str) -> HttpRequest {
        let request = HttpRequest::new(method, path);
        request.extensions.insert(NativeCrudAuthContext(json!({"tenant":"verified"})));
        request
    }

    #[tokio::test]
    async fn nested_routes_call_injected_service_without_dispatch_callback() {
        let app = NestFactory::create(ServiceModule, NestFactoryOptions::embedded(),
            Arc::new(nest_core::adapters::MemoryHttpAdapter)).await.unwrap();
        let mut list = trusted_request("GET", "/companies/7/items");
        list.query.insert("limit".into(), HttpValue::String("3".into()));
        let response = app.dispatch(list).await.unwrap();
        assert_eq!(response.status, Some(200));
        assert_eq!(to_json(response.body.as_ref().unwrap().downcast_ref::<HttpValue>().unwrap()).unwrap(),
            json!({"params":7, "auth":{"tenant":"verified"}, "limit":3}));
        let missing = app.dispatch(HttpRequest::new("GET", "/companies/7/items")).await.unwrap();
        assert_eq!(missing.status, Some(400));
        let mut bulk = trusted_request("POST", "/companies/7/items/bulk");
        bulk.body = from_json(json!({"bulk":[{"name":"a"},{"name":"b"}]})).unwrap();
        let response = app.dispatch(bulk).await.unwrap();
        assert_eq!(response.status, Some(201));
        assert_eq!(to_json(response.body.as_ref().unwrap().downcast_ref::<HttpValue>().unwrap()).unwrap(),
            json!([{"name":"a"},{"name":"b"}]));
        let disabled = app.dispatch(trusted_request("DELETE", "/companies/7/items/1")).await.unwrap();
        assert_eq!(disabled.status, Some(404));
        app.close().await.unwrap();
    }
}

#[tokio::test]
async fn partial_service_rejects_unspecified_actions() {
    use crud::{CrudHttpException, CrudRequestInterceptor, NativeCrudService, PreparedCrudRequest};
    use serde_json::Value;
    struct ListOnly;
    impl NativeCrudService for ListOnly {
        async fn get_many(&self, _: PreparedCrudRequest) -> Result<Value, CrudHttpException> {
            Ok(json!([]))
        }
    }
    let options: MergedCrudOptions = CrudOptions::new(ModelOptions::new("Item")).into();
    let request = || CrudRequestInterceptor::prepare(
        &Default::default(), None, &options, CrudActions::ReadAll, None,
    ).unwrap();
    assert_eq!(ListOnly.get_many(request()).await.unwrap(), json!([]));
    for error in [
        ListOnly.get_one(request()).await.unwrap_err(),
        ListOnly.create_one(request(), json!({})).await.unwrap_err(),
        ListOnly.update_one(request(), json!({})).await.unwrap_err(),
        ListOnly.delete_one(request()).await.unwrap_err(),
    ] {
        assert_eq!(error.status, 405);
        assert_eq!(error.code, "method-not-allowed");
    }
}

#[tokio::test]
async fn erased_service_preserves_overrides_and_unsupported_actions() {
    use crud::{BaseCrudService, CrudHttpException, CrudRequestInterceptor, NativeCrudService, PreparedCrudRequest};
    use serde_json::Value;
    use std::sync::Arc;

    struct ReadOnly;
    impl BaseCrudService for ReadOnly {
        async fn get_many(&self, _: PreparedCrudRequest) -> Result<Value, CrudHttpException> {
            Ok(json!([{"id": 42}]))
        }
    }

    struct Controller(Arc<dyn NativeCrudService>);
    impl crud::CrudController<()> for Controller {
        type Service = dyn NativeCrudService;
        fn service(&self) -> &Self::Service { self.0.as_ref() }
    }

    let controller = Controller(Arc::new(ReadOnly));
    let service = crud::CrudController::<()>::service(&controller);
    let options: MergedCrudOptions = CrudOptions::new(ModelOptions::new("Item")).into();
    let request = || CrudRequestInterceptor::prepare(
        &Default::default(), None, &options, CrudActions::ReadAll, None,
    ).unwrap();
    assert_eq!(service.fetch_many(request()).await.unwrap(), json!([{"id": 42}]));
    assert_eq!(service.remove_one(request()).await.unwrap_err().status, 405);
}
