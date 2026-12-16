use std::{future::Future, sync::Arc};

use nest_common::{
    HttpException, HttpRequest, HttpValue, IntoNativeResponse,
    contracts::{
        interceptor::InterceptorFuture,
        json_value::{from_json, to_json},
    },
};
use nest_core::router::{
    paths_explorer::RouteDefinition, router_execution_context::HandlerMetadata,
};
use serde_json::Value;

use crate::{
    BaseRouteName, CrudActions, CrudHttpException, CrudRequestInterceptor, CrudRoutesFactory,
    PreparedCrudRequest, QueryMap, create_crud_bad_request_exception,
};

impl CrudRoutesFactory {
    /// Build native Nest HTTP routes from the generated CRUD metadata.
    /// Resolve authentication from trusted request extensions in `context`.
    pub fn native_routes<F, Fut, C>(&self, execute: F, context: C) -> Vec<RouteDefinition>
    where
        F: Fn(CrudActions, PreparedCrudRequest, Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Value, CrudHttpException>> + Send + 'static,
        C: Fn(&HttpRequest) -> Option<Value> + Send + Sync + 'static,
    {
        let execute = Arc::new(execute);
        let context = Arc::new(context);
        let options = Arc::new(self.options.clone());
        let actions = Self::actions_map();

        self.routes_schema
            .iter()
            .filter(|route| route.enable && !route.override_route)
            .map(|route| {
                let method_name = route.name.as_str().to_owned();
                let action = actions[&route.name];
                let execute = Arc::clone(&execute);
                let context = Arc::clone(&context);
                let options = Arc::clone(&options);
                let status = match route.name {
                    BaseRouteName::CreateOneBase | BaseRouteName::CreateManyBase => 201,
                    BaseRouteName::DeleteOneBase
                        if !options.routes.delete_one_base.return_deleted =>
                    {
                        204
                    }
                    BaseRouteName::RecoverOneBase
                        if !options.routes.recover_one_base.return_recovered =>
                    {
                        204
                    }
                    _ => 200,
                };
                let mut handler = HandlerMetadata::new(
                    method_name.clone(),
                    Arc::new(move |request, _, _, _| -> InterceptorFuture {
                        let execute = Arc::clone(&execute);
                        let options = Arc::clone(&options);
                        let auth = context(&request);
                        Box::pin(async move {
                            let prepared = (|| {
                                let query = query_map(&request)?;
                                let params = request
                                    .params
                                    .iter()
                                    .map(|(key, value)| {
                                        text(value).map(|value| (key.clone(), value))
                                    })
                                    .collect::<Result<_, _>>()?;
                                CrudRequestInterceptor::prepare(
                                    &query,
                                    Some(&params),
                                    &options,
                                    action,
                                    auth.as_ref(),
                                )
                                .map_err(|_| create_crud_bad_request_exception())
                            })();
                            let prepared = match prepared {
                                Ok(request) => request,
                                Err(error) => return failure(error),
                            };
                            let body = match to_json(&request.body) {
                                Ok(body) => body,
                                Err(_) => return failure(create_crud_bad_request_exception()),
                            };
                            match execute(action, prepared, body).await {
                                Ok(value) => from_json(value)?.into_native_response(),
                                Err(error) => failure(error),
                            }
                        })
                    }),
                );
                handler.status = Some(status);
                RouteDefinition {
                    path: vec![route.path.clone()],
                    requestMethod: route.method.as_str().to_owned(),
                    targetCallback: handler,
                    methodName: method_name,
                    version: None,
                    filters: Vec::new(),
                }
            })
            .collect()
    }
}

fn query_map(request: &HttpRequest) -> Result<QueryMap, CrudHttpException> {
    request
        .query
        .iter()
        .map(|(key, value)| {
            let values = match value {
                HttpValue::Array(values) => {
                    values.iter().map(text).collect::<Result<Vec<_>, _>>()?
                }
                value => vec![text(value)?],
            };
            Ok((key.clone(), values))
        })
        .collect()
}

fn text(value: &HttpValue) -> Result<String, CrudHttpException> {
    match value {
        HttpValue::String(value) => Ok(value.clone()),
        HttpValue::Number(value) => Ok(value.to_string()),
        HttpValue::Integer(value) => Ok(value.to_string()),
        HttpValue::Unsigned(value) => Ok(value.to_string()),
        HttpValue::Bool(value) => Ok(value.to_string()),
        _ => Err(create_crud_bad_request_exception()),
    }
}

fn failure(exception: CrudHttpException) -> Result<nest_common::Instance, String> {
    let json = serde_json::to_value(exception).map_err(|error| error.to_string())?;
    HttpException::new(from_json(json)?, exception.status).into_native_response()
}
