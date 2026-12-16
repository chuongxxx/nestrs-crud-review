# CRUD Port Map

Source is e-polaris `libs/packages/crud/src`.

| TypeScript | Rust |
| --- | --- |
| `constants.ts` | `src/constants.rs` |
| `util.ts` | `src/util.rs` |
| `crud/*.ts` | `src/crud/*.rs` |
| `decorators/*.ts` | `src/decorators/*.rs` |
| `enums/*.ts` | `src/enums/*.rs` |
| `interceptors/*.ts` | `src/interceptors/*.rs` |
| `exceptions/crud-http.exception.ts` | `src/exceptions/crud_http_exception.rs` |
| `interfaces/*.ts` | `src/interfaces/*.rs` |
| `module/*.ts` | `src/module/*.rs` |
| `services/*.ts` | `src/services/*.rs` |
| `types/*.ts` | `src/types/*.rs` |

`CrudRequestInterceptor::prepare` uses the parser from `nestrs-crud-request`
for both database adapters. `intercept_parts` adapts that request to the
original public CRUD request shape.
