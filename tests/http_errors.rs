use crud::{
    BaseRouteName, Crud, CrudController, CrudRoutes, MergedCrudOptions, NativeCrudService,
    PreparedCrudRequest, native_http_crud_service_resource,
};
use nest_common::{
    HttpRequest, HttpValue,
    contracts::json_value::{from_json, to_json},
};
use nest_core::{Controller, HttpError, Injectable, Module, NestFactory, NestFactoryOptions};
use serde_json::{Value, json};
use std::sync::Arc;

fn error(status: u16, reason: String) -> HttpError {
    HttpError::Exception {
        status,
        response: from_json(json!({"error": {"code": reason, "params": {"status": status}}}))
            .unwrap(),
        errorCode: None,
    }
}

struct Item;
struct Service(Arc<HttpRequest>);

#[Injectable(scope = REQUEST)]
impl Service {
    #[Inject]
    fn new(#[Inject("REQUEST")] request: Arc<HttpRequest>) -> Self {
        Self(request)
    }
}

impl NativeCrudService<HttpError> for Service {
    async fn get_many(&self, req: PreparedCrudRequest) -> Result<Value, HttpError> {
        assert!(
            matches!(self.0.query.get("limit"), Some(HttpValue::String(value)) if value == "7")
        );
        Err(error(
            403,
            format!("limit={}", req.parsed.limit.unwrap_or_default()),
        ))
    }

    async fn get_one(&self, _: PreparedCrudRequest) -> Result<Value, HttpError> {
        Ok(json!({"id": 1}))
    }

    async fn create_one(&self, _: PreparedCrudRequest, body: Value) -> Result<Value, HttpError> {
        Ok(body)
    }

    async fn update_one(&self, _: PreparedCrudRequest, body: Value) -> Result<Value, HttpError> {
        Ok(body)
    }

    async fn delete_one(&self, _: PreparedCrudRequest) -> Result<Value, HttpError> {
        Ok(json!({"removed": true}))
    }

    async fn recover_one(&self, _: PreparedCrudRequest) -> Result<Value, HttpError> {
        Ok(json!({"recovered": true}))
    }
}

#[Crud(model = Item, alwaysPaginate = true, softDelete = true)]
struct ItemsController {
    service: Arc<Service>,
}

impl CrudController<Item> for ItemsController {
    type Service = Service;
    fn service(&self) -> &Service {
        &self.service
    }
}

#[Controller(
    path = "items",
    scope = REQUEST,
    crud = native_http_crud_service_resource::<ItemsController, Item>(ItemsController::options)
        .with_request_error(|message| error(400, message))
)]
impl ItemsController {
    #[Inject]
    fn new(service: Arc<Service>) -> Self {
        Self { service }
    }
}

#[CrudRoutes(native)]
impl ItemsController {
    fn options() -> MergedCrudOptions {
        let mut options = Self::crud_options();
        options.routes.exclude = vec![BaseRouteName::CreateManyBase, BaseRouteName::ReplaceOneBase];
        options.routes.delete_one_base.return_deleted = true;
        options.routes.recover_one_base.return_recovered = true;
        options
    }

    #[Override("getOneBase")]
    async fn fetch(
        &self,
        #[ParsedRequest] request: PreparedCrudRequest,
    ) -> Result<Value, HttpError> {
        Err(error(
            409,
            format!("params={}", request.parsed.paramsFilter.len()),
        ))
    }
}

#[Module(providers = [Service], controllers = [ItemsController])]
#[derive(Default)]
struct TestModule;

#[tokio::test]
async fn native_http_preserves_service_override_and_parser_errors() {
    let app = NestFactory::create(
        TestModule,
        NestFactoryOptions::embedded(),
        Arc::new(nest_core::adapters::MemoryHttpAdapter),
    )
    .await
    .unwrap();

    for (path, limit, status, expected) in [
        ("/items", "7", 403, Some("limit=7")),
        ("/items/1", "3", 409, Some("params=1")),
        ("/items", "invalid", 400, None),
    ] {
        let mut request = HttpRequest::new("GET", path);
        request
            .query
            .insert("limit".into(), HttpValue::String(limit.into()));
        let response = app.dispatch(request).await.unwrap();
        let body = to_json(
            response
                .body
                .as_ref()
                .unwrap()
                .downcast_ref::<HttpValue>()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(response.status, Some(status), "{path} {body}");
        assert_eq!(body["error"]["params"]["status"], status);
        if let Some(code) = expected {
            assert_eq!(body["error"]["code"], code);
        } else {
            assert!(body["error"]["code"].as_str().unwrap().contains("limit"));
        }
    }

    for (method, path, status) in [
        ("POST", "/items", 201),
        ("PUT", "/items/1", 404),
        ("POST", "/items/bulk", 404),
        ("DELETE", "/items/1", 200),
        ("PATCH", "/items/1/recover", 200),
    ] {
        let mut request = HttpRequest::new(method, path);
        request.body = from_json(json!({"name":"example"})).unwrap();
        let response = app.dispatch(request).await.unwrap();
        assert_eq!(response.status, Some(status), "{method} {path}");
    }
    app.close().await.unwrap();
}
