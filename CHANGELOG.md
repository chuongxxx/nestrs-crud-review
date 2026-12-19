# Changelog

## 0.2.10

- Allow `CrudController::Service` to be unsized. Inject `dyn NativeCrudService<E>` and dispatch through the existing `CrudRepository` methods, preserving typed bulk payloads, HTTP errors and per-action overrides. Concrete services continue to implement async methods.

## 0.2.5

- Add native_http_crud_service_resource for NativeCrudService<HttpError> with the existing Nest controller and request-scoped DI pipeline.
- Forward dynamic HTTP errors from services and typed overrides to the Nest exception layer. Expose with_request_error for query validation.
- Keep CrudHttpException as the default service error. Manual NativeCrudOverride closures returning explicit errors now use Err(error.into()).

## 0.2.3

- Add declarative native CRUD registration on the controller resolved by Nest DI.
- Preserve controller guards, request-context resolution, and typed overrides.
- Require the published CRUD macros 0.1.2 for native override bindings.

## 0.2.1

- Bind native controller overrides while retaining route metadata; use published Request and Macros fixes.
