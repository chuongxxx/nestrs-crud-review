#![cfg(feature = "native-http")]

use std::sync::{Arc, Mutex};

use crud::{
    BaseRouteName, CrudActions, CrudOptions, CrudRoutesFactory, MergedCrudOptions, ModelOptions,
    ParamOption,
};
use nest_core::common::{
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
