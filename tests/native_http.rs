#![cfg(feature = "native-http")]

use std::sync::{Arc, Mutex};

use crud::{BaseRouteName, CrudActions, CrudOptions, CrudRoutesFactory, ModelOptions, ParamOption};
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
    let mut factory = CrudRoutesFactory::new("CrudHttpItem", options);
    factory.options.auth.persist = Some(Arc::new(|actor| json!({ "tenant": actor["tenant"] })));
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
