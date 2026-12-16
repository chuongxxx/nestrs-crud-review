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

## Verification

Use Rust 1.90 or later. The native HTTP feature is verified with the published
NestRS Core 0.2.3 and Common 0.1.3:

```sh
cargo test --locked --all-targets --features native-http
```

For an implicit route override, the handler must match a base route name
(e.g. `get_one_base`) or its form without `Base` (e.g. `get_one`).
For custom names, specify the route explicitly with
`#[Override("getOneBase")]`.

For a native controller with override metadata, construct
`CrudRoutesFactory::from_merged(std::any::type_name::<MyController>(), options)`
after registering the `#[CrudRoutes]` metadata, and use
`native_routes_with_overrides`. Bind each active overriding method name to a
typed application callback; an unbound or duplicate override fails startup
instead of falling through to the base callback. The original
`native_routes` API remains available for applications without that binding.

## Maintainer releases

The release workflow runs the same checks as pull requests. On the upstream
`main` branch it skips versions already present in the crates.io index, including
yanked versions. For a new version it also verifies `cargo publish --locked
--dry-run`. Configure crates.io Trusted Publishing for this repository,
`release.yml`, and the GitHub environment `crates-io`. No long-lived token is required.
