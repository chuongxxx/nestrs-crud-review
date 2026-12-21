use indexmap::IndexMap;
use std::{
    any::{TypeId, type_name},
    future::Future,
    marker::PhantomData,
    pin::Pin,
    sync::Arc,
};

use nest_common::{
    HttpException, HttpRequest, HttpValue, IntoNativeResponse, RouteFailure,
    contracts::{
        interceptor::InterceptorFuture,
        json_value::{from_json, to_json},
    },
};
use nest_core::{
    HttpError, ModuleRef,
    injector::instance_wrapper::{ContextId, InjectionToken},
    interfaces::NativeMetadataEntry,
    router::{
        paths_explorer::RouteDefinition,
        router_execution_context::{HandlerMetadata, NativeHttpEnhancers},
    },
};
use serde_json::Value;

use crate::{
    BaseRouteName, CrudActions, CrudHttpException, CrudRequestInterceptor, CrudRoutesFactory,
    MergedCrudOptions, PreparedCrudRequest, QueryMap, R, create_crud_bad_request_exception,
};

pub type NativeCrudFuture<E = CrudHttpException> =
    Pin<Box<dyn Future<Output = Result<Value, E>> + Send>>;

/// Keep application HTTP exceptions intact until the native exception pipeline runs.
#[derive(Debug)]
pub enum NativeCrudError {
    Crud(CrudHttpException),
    Http(HttpError),
}

impl From<CrudHttpException> for NativeCrudError {
    fn from(error: CrudHttpException) -> Self {
        Self::Crud(error)
    }
}

impl From<HttpError> for NativeCrudError {
    fn from(error: HttpError) -> Self {
        Self::Http(error)
    }
}

impl From<CrudHttpException> for HttpError {
    fn from(error: CrudHttpException) -> Self {
        let response = HttpValue::Object(
            [
                ("code".into(), HttpValue::from(error.code)),
                ("key".into(), HttpValue::from(error.key)),
                ("message".into(), HttpValue::from(error.message)),
            ]
            .into(),
        );
        HttpError::Exception {
            status: error.status,
            response,
            errorCode: None,
        }
    }
}

pub(crate) fn method_not_allowed() -> CrudHttpException {
    CrudHttpException {
        status: 405,
        code: "method-not-allowed",
        key: "errors.common.methodNotAllowed",
        message: "Method not allowed",
    }
}

/// An override callback runs after the same native request parsing as a base route.
pub type NativeCrudOverride =
    Arc<dyn Fn(PreparedCrudRequest, Value) -> NativeCrudFuture<NativeCrudError> + Send + Sync>;

type ContextualOverride = Arc<
    dyn Fn(ContextId, PreparedCrudRequest, Value) -> NativeCrudFuture<NativeCrudError>
        + Send
        + Sync,
>;

/// A controller with compile-time native CRUD override bindings.
pub trait NativeCrudController: Send + Sync + 'static {
    /// Register the controller's override metadata before route generation.
    fn register_native_crud_routes();

    /// Return the generated callback for a handler, if it is auto-bound.
    fn bind_native_crud_override(self: Arc<Self>, handler: &str) -> Option<NativeCrudOverride>;
}

#[doc(hidden)]
pub use serde_json as native_crud_json;

#[doc(hidden)]
pub fn native_crud_response_error() -> NativeCrudError {
    CrudHttpException {
        status: 500,
        code: "internal-server-error",
        key: "errors.common.internal",
        message: "Internal server error",
    }
    .into()
}

/// Trusted authentication state for native CRUD, supplied by a guard or
/// authentication middleware. Never populate it from query or body fields.
#[derive(Debug, Clone)]
pub struct NativeCrudAuthContext(pub Value);

/// HTTP-capable CRUD service contract. Unlike the legacy CrudService trait,
/// this receives the complete PreparedCrudRequest (including authPersist,
/// joins and transformation options) and guarantees Send futures.
/// The JSON boundary preserves partial updates and explicit null values;
/// persistence adapters may perform their own typed DTO conversion.
///
/// Use `dyn NativeCrudService<E>` to inject a service selected at runtime.
/// Concrete implementations retain their async methods. Dynamic dispatch uses
/// the object-safe [crate::CrudRepository] operations implemented for each
/// service, so typed and erased controllers share the same overrides.
pub trait NativeCrudService<E: From<CrudHttpException> = CrudHttpException>:
    crate::CrudRepository<E> + Send + Sync + 'static
{
    fn get_many(
        &self,
        _request: PreparedCrudRequest,
    ) -> impl Future<Output = Result<Value, E>> + Send
    where
        Self: Sized,
    {
        async { Err(method_not_allowed().into()) }
    }
    fn get_one(
        &self,
        _request: PreparedCrudRequest,
    ) -> impl Future<Output = Result<Value, E>> + Send
    where
        Self: Sized,
    {
        async { Err(method_not_allowed().into()) }
    }
    fn create_one(
        &self,
        _request: PreparedCrudRequest,
        _body: Value,
    ) -> impl Future<Output = Result<Value, E>> + Send
    where
        Self: Sized,
    {
        async { Err(method_not_allowed().into()) }
    }
    fn create_many(
        &self,
        _request: PreparedCrudRequest,
        _body: crate::CreateManyDto<Value>,
    ) -> impl Future<Output = Result<Value, E>> + Send
    where
        Self: Sized,
    {
        async { Err(method_not_allowed().into()) }
    }
    fn update_one(
        &self,
        _request: PreparedCrudRequest,
        _body: Value,
    ) -> impl Future<Output = Result<Value, E>> + Send
    where
        Self: Sized,
    {
        async { Err(method_not_allowed().into()) }
    }
    fn replace_one(
        &self,
        _request: PreparedCrudRequest,
        _body: Value,
    ) -> impl Future<Output = Result<Value, E>> + Send
    where
        Self: Sized,
    {
        async { Err(method_not_allowed().into()) }
    }
    fn delete_one(
        &self,
        _request: PreparedCrudRequest,
    ) -> impl Future<Output = Result<Value, E>> + Send
    where
        Self: Sized,
    {
        async { Err(method_not_allowed().into()) }
    }
    fn recover_one(
        &self,
        _request: PreparedCrudRequest,
    ) -> impl Future<Output = Result<Value, E>> + Send
    where
        Self: Sized,
    {
        async { Err(method_not_allowed().into()) }
    }
}

pub type NativeCrudServiceExecutor<T, E = CrudHttpException> =
    fn(Arc<T>, CrudActions, PreparedCrudRequest, Value) -> NativeCrudFuture<E>;

/// Bind generated routes directly to the service exposed by CrudController,
/// as NestJSx CrudRoutesFactory does. No per-controller action dispatcher or
/// manually constructed controller is required. The standard authentication
/// context is read from trusted request extensions after the Core guards.
pub fn native_crud_service_resource<T, M>(
    options: fn() -> MergedCrudOptions,
) -> NativeCrudResource<T, NativeCrudServiceExecutor<T>>
where
    T: NativeCrudController + crate::CrudController<M>,
    T::Service: NativeCrudService,
    M: 'static,
{
    NativeCrudResource::new(
        options,
        dispatch_service::<T, M, CrudHttpException> as NativeCrudServiceExecutor<T>,
    )
    .with_auth_context(|request| {
        request
            .extensions
            .get::<NativeCrudAuthContext>()
            .map(|context| context.0.clone())
    })
}

/// Service binding for controllers that return native HTTP exceptions.
pub fn native_http_crud_service_resource<T, M>(
    options: fn() -> MergedCrudOptions,
) -> NativeCrudResource<T, NativeCrudServiceExecutor<T, HttpError>>
where
    T: NativeCrudController + crate::CrudController<M>,
    T::Service: NativeCrudService<HttpError>,
    M: 'static,
{
    NativeCrudResource {
        options,
        execute: dispatch_service::<T, M, HttpError>,
        auth_context: |request| {
            request
                .extensions
                .get::<NativeCrudAuthContext>()
                .map(|auth| auth.0.clone())
        },
        request_error: None,
        controller: PhantomData,
    }
}

fn dispatch_service<T, M, E>(
    controller: Arc<T>,
    action: CrudActions,
    request: PreparedCrudRequest,
    body: Value,
) -> NativeCrudFuture<E>
where
    E: From<CrudHttpException> + Send + 'static,
    T: NativeCrudController + crate::CrudController<M>,
    T::Service: NativeCrudService<E>,
    M: 'static,
{
    Box::pin(async move {
        use crate::CrudRepository;
        let service = controller.service();
        match action {
            CrudActions::ReadAll => service.fetch_many(request).await,
            CrudActions::ReadOne => service.fetch_one(request).await,
            CrudActions::CreateOne => service.insert_one(request, body).await,
            CrudActions::CreateMany => {
                let bulk = body
                    .get("bulk")
                    .and_then(Value::as_array)
                    .filter(|bulk| !bulk.is_empty())
                    .cloned()
                    .ok_or_else(create_crud_bad_request_exception)?;
                service
                    .insert_many(request, crate::CreateManyDto::new(bulk))
                    .await
            }
            CrudActions::UpdateOne => service.patch_one(request, body).await,
            CrudActions::ReplaceOne => service.put_one(request, body).await,
            CrudActions::DeleteOne => service.remove_one(request).await,
            CrudActions::RecoverOne => service.restore_one(request).await,
            // DeleteAll is an action metadata value, not a generated base route.
            CrudActions::DeleteAll => Err(method_not_allowed().into()),
        }
    })
}

/// Declarative resource for Nest Core's `#[Controller(crud = ...)]`.
///
/// Base actions run on the actual controller selected by Nest DI for the
/// current request. Overrides on that controller use `#[CrudRoutes(native)]`.
/// The resource adds no providers and does not construct a second controller.
pub struct NativeCrudResource<T, F> {
    options: fn() -> MergedCrudOptions,
    execute: F,
    auth_context: fn(&HttpRequest) -> Option<Value>,
    request_error: Option<fn(String) -> HttpError>,
    controller: PhantomData<fn() -> T>,
}

impl<T, F, Fut, E> NativeCrudResource<T, F>
where
    T: NativeCrudController,
    F: Fn(Arc<T>, CrudActions, PreparedCrudRequest, Value) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Result<Value, E>> + Send + 'static,
    E: Into<NativeCrudError> + 'static,
{
    pub fn new(options: fn() -> MergedCrudOptions, execute: F) -> Self
    where
        Fut: Future<Output = Result<Value, CrudHttpException>>,
    {
        Self {
            options,
            execute,
            auth_context: |_| None,
            request_error: None,
            controller: PhantomData,
        }
    }

    /// Map request parser failures before dispatch without losing the parser message.
    pub fn with_request_error(mut self, map: fn(String) -> HttpError) -> Self {
        self.request_error = Some(map);
        self
    }

    /// Read authenticated application state, normally from trusted request extensions.
    /// Core's controller guards run before this callback. Do not trust client fields.
    pub fn with_auth_context(mut self, auth_context: fn(&HttpRequest) -> Option<Value>) -> Self {
        self.auth_context = auth_context;
        self
    }

    /// Emit metadata only for explicitly typed operations. Use the same
    /// handler names as the router, including custom CRUD overrides.
    #[doc(hidden)]
    pub fn metadata(&self) -> Vec<NativeMetadataEntry> {
        let options = (self.options)();
        if options.openapi.is_empty() {
            return Vec::new();
        }
        T::register_native_crud_routes();
        let target = type_name::<T>();
        let overrides = R::overrides(target);
        let actions = CrudRoutesFactory::actions_map();
        // The factory synthesizes an internal getMany serializer name.
        // Use it for routing only. OpenAPI keys refer to the declared DTOs.
        let factory = CrudRoutesFactory::from_merged(target, options.clone());
        let schema = |name: &str| {
            let (name, document) = options.openapi.get(name)?();
            Some(serde_json::json!({"name":name, "schemas":document["schemas"]}))
        };
        factory.routes_schema.iter().filter(|route| route.enable).filter_map(|route| {
            let action = actions[&route.name];
            let request = match action {
                CrudActions::CreateOne => options.dto.create.as_deref(),
                CrudActions::UpdateOne => options.dto.update.as_deref(),
                CrudActions::ReplaceOne => options.dto.replace.as_deref(),
                _ => None,
            }.and_then(schema);
            let response = options.swagger_responses.by_action(action)
                .or_else(|| options.serialize.by_action(action))
                .and_then(|target| target.type_name()).and_then(schema);
            if request.is_none() && response.is_none() {
                return None;
            }
            let method = overrides.iter().find(|(key, _)| key == &route.name)
                .map(|(_, name)| name.clone())
                .unwrap_or_else(|| route.name.as_str().to_owned());
            let document = serde_json::json!({"request":request, "response":response});
            Some(NativeMetadataEntry {
                key: "crud:openapi".to_owned(),
                method: Some(method),
                value: nest_common::MetadataValue::String(document.to_string()),
            })
        }).collect()
    }

    /// Core 0.2's resource hook cannot return a Result. Reject invalid route
    /// declarations instead of mounting a partial or fallback router.
    #[doc(hidden)]
    pub fn routes(&self, module: ModuleRef, class: NativeHttpEnhancers) -> Vec<RouteDefinition> {
        self.try_routes(module, class)
            .unwrap_or_else(|error| panic!("Invalid CRUD resource {}: {error}", type_name::<T>()))
    }

    /// Fallible equivalent of the Core extension hook.
    pub fn try_routes(
        &self,
        module: ModuleRef,
        class: NativeHttpEnhancers,
    ) -> Result<Vec<RouteDefinition>, String> {
        T::register_native_crud_routes();
        let factory = CrudRoutesFactory::from_merged(type_name::<T>(), (self.options)());
        let bindings = factory.bind_native_overrides(|handler, _| {
            let module = module.clone();
            let handler = handler.to_owned();
            let callback: ContextualOverride = Arc::new(move |context, request, body| {
                let module = module.clone();
                let handler = handler.clone();
                Box::pin(async move {
                    let controller = resolve_controller::<T>(&module, &context).await?;
                    // Published macro overrides can only bind against an Arc<T>.
                    // Failure must not run the base operation.
                    let callback = controller
                        .bind_native_crud_override(&handler)
                        .ok_or_else(native_crud_response_error)?;
                    callback(request, body).await
                })
            });
            Some(callback)
        })?;
        let execute = Arc::new(self.execute.clone());
        let mut routes = factory.build_native_routes(
            move |context, action, request, body| {
                let module = module.clone();
                let execute = Arc::clone(&execute);
                async move {
                    let controller = resolve_controller::<T>(&module, &context).await?;
                    execute(controller, action, request, body)
                        .await
                        .map_err(Into::<NativeCrudError>::into)
                }
            },
            self.auth_context,
            bindings,
            self.request_error,
        );
        for route in &mut routes {
            route.targetCallback.controller = Some(TypeId::of::<T>());
            route.targetCallback.setNativeEnhancerLayers(
                class.clone(),
                NativeHttpEnhancers::default(),
                &mut route.filters,
            );
        }
        Ok(routes)
    }
}

async fn resolve_controller<T: NativeCrudController>(
    module: &ModuleRef,
    context: &ContextId,
) -> Result<Arc<T>, NativeCrudError> {
    module
        .resolveController(&InjectionToken::of::<T>(), context)
        .await
        .map_err(|_| native_crud_response_error())?
        .downcast::<T>()
        .map_err(|_| native_crud_response_error())
}

impl CrudRoutesFactory {
    /// Build and bind all typed overrides for an already constructed controller.
    /// Use `#[CrudRoutes(native)]` on its inherent impl. Application construction
    /// or DI still supplies the controller, base CRUD executor and auth context.
    pub fn native_routes_for<T, F, Fut, C>(
        options: MergedCrudOptions,
        controller: Arc<T>,
        execute: F,
        context: C,
    ) -> Result<Vec<RouteDefinition>, String>
    where
        T: NativeCrudController,
        F: Fn(CrudActions, PreparedCrudRequest, Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Value, CrudHttpException>> + Send + 'static,
        C: Fn(&HttpRequest) -> Option<Value> + Send + Sync + 'static,
    {
        Self::native_routes_for_with_fallback(options, controller, execute, context, |_, _| None)
    }

    /// Like `native_routes_for`, while allowing manual overrides to provide a
    /// custom binder. The fallback is only consulted for unbound handlers.
    pub fn native_routes_for_with_fallback<T, F, Fut, C, B>(
        options: MergedCrudOptions,
        controller: Arc<T>,
        execute: F,
        context: C,
        mut fallback: B,
    ) -> Result<Vec<RouteDefinition>, String>
    where
        T: NativeCrudController,
        F: Fn(CrudActions, PreparedCrudRequest, Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Value, CrudHttpException>> + Send + 'static,
        C: Fn(&HttpRequest) -> Option<Value> + Send + Sync + 'static,
        B: FnMut(&str, BaseRouteName) -> Option<NativeCrudOverride>,
    {
        T::register_native_crud_routes();
        Self::from_merged(std::any::type_name::<T>(), options).native_routes_with_overrides(
            execute,
            context,
            |handler, route| {
                Arc::clone(&controller)
                    .bind_native_crud_override(handler)
                    .or_else(|| fallback(handler, route))
            },
        )
    }

    /// Build native Nest HTTP routes from the generated CRUD metadata.
    /// Resolve authentication from trusted request extensions in `context`.
    pub fn native_routes<F, Fut, C>(&self, execute: F, context: C) -> Vec<RouteDefinition>
    where
        F: Fn(CrudActions, PreparedCrudRequest, Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Value, CrudHttpException>> + Send + 'static,
        C: Fn(&HttpRequest) -> Option<Value> + Send + Sync + 'static,
    {
        self.build_native_routes(
            move |_, action, request, body| execute(action, request, body),
            context,
            IndexMap::new(),
            None,
        )
    }

    /// Bind handlers registered by `#[CrudRoutes]` to the existing native route,
    /// retaining its verb, path, request parsing and HTTP status. Construct this
    /// factory with the fully qualified controller type name. Disabled routes
    /// stay disabled; duplicate or unbound active overrides fail at startup.
    pub fn native_routes_with_overrides<F, Fut, C, B>(
        &self,
        execute: F,
        context: C,
        mut bind: B,
    ) -> Result<Vec<RouteDefinition>, String>
    where
        F: Fn(CrudActions, PreparedCrudRequest, Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Value, CrudHttpException>> + Send + 'static,
        C: Fn(&HttpRequest) -> Option<Value> + Send + Sync + 'static,
        B: FnMut(&str, BaseRouteName) -> Option<NativeCrudOverride>,
    {
        let bindings = self.bind_native_overrides(|handler, route| {
            bind(handler, route).map(|callback| {
                let contextual: ContextualOverride =
                    Arc::new(move |_, request, body| callback(request, body));
                contextual
            })
        })?;
        Ok(self.build_native_routes(
            move |_, action, request, body| execute(action, request, body),
            context,
            bindings,
            None,
        ))
    }

    fn bind_native_overrides(
        &self,
        mut bind: impl FnMut(&str, BaseRouteName) -> Option<ContextualOverride>,
    ) -> Result<IndexMap<BaseRouteName, (String, ContextualOverride)>, String> {
        let mut bindings = IndexMap::new();
        for (route, handler) in R::overrides(&self.target) {
            if !self
                .routes_schema
                .iter()
                .any(|item| item.name == route && item.enable)
            {
                continue;
            }
            if bindings.contains_key(&route) {
                return Err(format!(
                    "Duplicate native CRUD override for {}",
                    route.as_str()
                ));
            }
            let callback = bind(&handler, route)
                .ok_or_else(|| format!("Missing native CRUD override binding: {handler}"))?;
            bindings.insert(route, (handler, callback));
        }
        Ok(bindings)
    }

    fn build_native_routes<F, Fut, C, E>(
        &self,
        execute: F,
        context: C,
        bindings: IndexMap<BaseRouteName, (String, ContextualOverride)>,
        request_error: Option<fn(String) -> HttpError>,
    ) -> Vec<RouteDefinition>
    where
        F: Fn(ContextId, CrudActions, PreparedCrudRequest, Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Value, E>> + Send + 'static,
        E: Into<NativeCrudError>,
        C: Fn(&HttpRequest) -> Option<Value> + Send + Sync + 'static,
    {
        let execute = Arc::new(execute);
        let context = Arc::new(context);
        let options = Arc::new(self.options.clone());
        let actions = Self::actions_map();

        self.routes_schema
            .iter()
            .filter(|route| {
                route.enable && (!route.override_route || bindings.contains_key(&route.name))
            })
            .map(|route| {
                let binding = bindings.get(&route.name).cloned();
                let method_name = binding
                    .as_ref()
                    .map(|(name, _)| name.clone())
                    .unwrap_or_else(|| route.name.as_str().to_owned());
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
                    Arc::new(move |request, _, context_id, _| -> InterceptorFuture {
                        let execute = Arc::clone(&execute);
                        let options = Arc::clone(&options);
                        let auth = context(&request);
                        let callback = binding.as_ref().map(|(_, callback)| Arc::clone(callback));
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
                                .map_err(|error| {
                                    match request_error {
                                        Some(map) => NativeCrudError::Http(map(error.to_string())),
                                        None => NativeCrudError::Crud(
                                            create_crud_bad_request_exception(),
                                        ),
                                    }
                                })
                            })();
                            let prepared = match prepared {
                                Ok(request) => request,
                                Err(error) => return failure(error),
                            };
                            let body = match to_json(&request.body) {
                                Ok(body) => body,
                                Err(_) => {
                                    return failure(create_crud_bad_request_exception().into());
                                }
                            };
                            let transform = prepared.parsed.classTransformOptions.clone();
                            let output = match callback {
                                Some(callback) => callback(context_id, prepared, body).await,
                                None => execute(context_id, action, prepared, body)
                                    .await
                                    .map_err(Into::into),
                            };
                            match output {
                                Ok(value) => {
                                    let value = crate::CrudResponseInterceptor::serialize_for_request(
                                        &options, action, value, transform.as_ref(),
                                    ).map_err(|_| "Invalid CRUD response or transform options".to_owned())?;
                                    from_json(value)?.into_native_response()
                                }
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

fn failure(error: NativeCrudError) -> Result<nest_common::Instance, String> {
    let exception = match error {
        NativeCrudError::Http(error) => return RouteFailure(error).into_native_response(),
        NativeCrudError::Crud(error) => error,
    };
    let json = serde_json::to_value(exception).map_err(|error| error.to_string())?;
    HttpException::new(from_json(json)?, exception.status).into_native_response()
}

#[cfg(test)]
#[test]
fn native_openapi_preserves_the_declared_page_response() {
    struct Pages;
    impl NativeCrudController for Pages {
        fn register_native_crud_routes() {}
        fn bind_native_crud_override(self: Arc<Self>, _: &str) -> Option<NativeCrudOverride> {
            None
        }
    }
    fn options() -> MergedCrudOptions {
        let mut options: MergedCrudOptions =
            crate::CrudOptions::new(crate::ModelOptions::new("Item")).into();
        options.params.insert("id".into(), crate::ParamOption::primary_number("id"));
        options.query.always_paginate = true;
        options.routes.only = vec![BaseRouteName::GetManyBase];
        options.serialize.get_many = Some(crate::SerializeTarget::Type("items::Page".into()));
        options.openapi.insert("items::Page", || {
            ("Page".into(), serde_json::json!({"schemas":{"Page":{"type":"object"}}}))
        });
        options
    }
    let resource = NativeCrudResource::<Pages, _>::new(options, |_, _, _, _| async {
        Ok::<Value, CrudHttpException>(Value::Null)
    });
    let entries = resource.metadata();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].method.as_deref(), Some(BaseRouteName::GetManyBase.as_str()));
    let nest_common::MetadataValue::String(raw) = &entries[0].value else {
        panic!("expected CRUD document");
    };
    let doc: Value = serde_json::from_str(raw).unwrap();
    assert_eq!(doc["response"]["name"], "Page");

    fn separate_envelope() -> MergedCrudOptions {
        let mut config = options();
        config.swagger_responses.get_many = config.serialize.get_many.take();
        config.serialize.get_many = Some(crate::SerializeTarget::Type("items::Row".into()));
        config
    }
    let typed = NativeCrudResource::<Pages, _>::new(separate_envelope, |_, _, _, _| async {
        Ok::<Value, CrudHttpException>(Value::Null)
    });
    let typed_entries = typed.metadata();
    let nest_common::MetadataValue::String(typed_raw) = &typed_entries[0].value else {
        panic!("expected envelope metadata");
    };
    assert_eq!(typed_raw, raw);
}

#[cfg(test)]
mod response_tests {
    use crate::{
        BaseRouteName, CrudActions, CrudOptions, CrudRoutesFactory, MergedCrudOptions,
        ModelOptions, ParamOption, SerializeTarget,
    };
    use nest_common::{HttpRequest, HttpResponse, HttpValue, contracts::json_value::to_json};
    use nest_core::injector::instance_wrapper::ContextId;
    use serde_json::{Value, json};
    use std::sync::{Arc, Mutex};

    #[derive(class_transformer::TransformDto)]
    #[allow(dead_code)]
    struct Item {
        #[expose]
        id: u32,
        #[expose(name = "displayName")]
        display_name: Option<String>,
        #[expose]
        absent: Option<bool>,
        #[expose(groups = ["staff"])]
        notes: String,
        #[exclude]
        secret: String,
    }

    #[tokio::test]
    async fn generated_handlers_transform_rows_lists_and_pages_per_request() {
        Item::register_transformer_metadata();
        let mut options = CrudOptions::new(ModelOptions::new("Item"));
        options
            .params
            .insert("id".into(), ParamOption::primary_number("id"));
        options.routes.only = vec![BaseRouteName::GetOneBase, BaseRouteName::GetManyBase];
        options.class_transform_options = Some(json!({"excludeExtraneousValues": true}));
        options.serialize.get = Some(SerializeTarget::Type(std::any::type_name::<Item>().into()));
        let mut options: MergedCrudOptions = options.into();
        options.auth.groups = Some(Arc::new(|actor| {
            if actor["staff"] == true {
                vec!["staff".into()]
            } else {
                vec![]
            }
        }));
        for staff in [false, true, false] {
            for page in [true, false] {
                let factory = CrudRoutesFactory::from_merged("ItemController", options.clone());
                let routes = factory.native_routes(
                    move |action, _, _| async move {
                        let row = json!({"id":1,"displayName":null,"secret":"hidden","extra":1,"notes":"staff"});
                        Ok(match action {
                            CrudActions::ReadOne => row,
                            _ if page => json!({"data":[row],"count":1,"page":1,"pageCount":2,"total":2,"extra":5}),
                            _ => json!([row]),
                        })
                    },
                    move |_| Some(json!({"staff":staff})),
                );
                assert_eq!(routes.len(), 2);
                for route in routes {
                    let single = route.path == ["/:id"];
                    let mut request = HttpRequest::new("GET", if single { "/1" } else { "/" });
                    if single {
                        request
                            .params
                            .insert("id".into(), HttpValue::String("1".into()));
                    }
                    let output = (route.targetCallback.handler)(
                        Arc::new(request),
                        Arc::new(Mutex::new(HttpResponse::default())),
                        ContextId::new(),
                        Vec::new(),
                    )
                    .await
                    .unwrap();
                    let actual =
                        to_json(output.as_ref().downcast_ref::<HttpValue>().unwrap()).unwrap();
                    let mut row = json!({"id":1,"displayName":null});
                    if staff {
                        row["notes"] = Value::String("staff".into());
                    }
                    let expected = if single {
                        row
                    } else if page {
                        json!({"data":[row],"count":1,"page":1,"pageCount":2,"total":2})
                    } else {
                        json!([row])
                    };
                    assert_eq!(actual, expected);
                }
            }
        }
    }
}
