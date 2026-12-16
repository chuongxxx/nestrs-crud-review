# nestrs-crud

Rust parity port for the upstream TypeScript `libs/packages/crud` package.

The crate keeps the same public module shape as upstream: constants, decorators,
enums, interceptors, interfaces, module config service, CRUD helpers, services,
and types. Runtime decorators/reflection are represented as explicit metadata
builders and registries because Rust does not have TypeScript runtime decorators.

Use `CrudRequestInterceptor::prepare` to build a typed request from query and
route parameters, CRUD options, and the trusted request context. The SeaORM and
MongoDB adapters both accept this request. The `CrudHttpException` helpers
expose the e-polaris response fields for HTTP 400 and 404.

With the `native-http` feature, `CrudRoutesFactory::native_routes` builds Nest
Core route definitions and delegates each action to an async callback. The
callback receives the prepared request and JSON body. Request context comes
from the application-provided callback, which can read trusted request
extensions. Register the generated definitions with the native controller.
