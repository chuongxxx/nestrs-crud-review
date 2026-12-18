use std::sync::Arc;

use crud::{
    CrudActions, CrudOptions, CrudRequestInterceptor, MergedCrudOptions, ModelOptions, ParamOption,
    QueryMap, create_crud_bad_request_exception, create_crud_not_found_exception,
};
use serde_json::json;

#[test]
fn prepares_route_types_join_fields_and_auth_once_for_backends() {
    let mut options: MergedCrudOptions = CrudOptions::new(ModelOptions::new("Order")).into();
    options
        .params
        .insert("id".into(), ParamOption::primary_number("order_id"));
    options.auth.property = Some("actor".into());
    options.auth.filter = Some(Arc::new(|actor| Some(json!({ "tenant": actor["tenant"] }))));
    options.auth.persist = Some(Arc::new(|actor| json!({ "tenant": actor["tenant"] })));
    let query = QueryMap::from_iter([
        ("join".into(), vec!["line_items||sku,quantity".into()]),
        ("filter".into(), vec!["status||$eq||open".into()]),
        ("or".into(), vec!["qty||$in||9".into()]),
    ]);
    let params = [("id".into(), "42".into())].into_iter().collect();
    let actor = json!({ "actor": { "tenant": 17 } });
    let prepared = CrudRequestInterceptor::prepare(
        &query,
        Some(&params),
        &options,
        CrudActions::ReadOne,
        Some(&actor),
    )
    .unwrap();
    assert_eq!(prepared.parsed.paramsFilter[0].field, "order_id");
    assert_eq!(prepared.parsed.paramsFilter[0].value, Some(json!(42)));
    assert_eq!(
        prepared.parsed.join[0].select.as_deref(),
        Some(["sku".to_owned(), "quantity".to_owned()].as_slice())
    );
    assert_eq!(prepared.parsed.authPersist, Some(json!({ "tenant": 17 })));
    let search = prepared.parsed.search.unwrap();
    assert_eq!(search["$and"][1], json!({ "tenant": 17 }));
    assert_eq!(
        search["$and"][0]["$or"][1]["$and"][0]["qty"]["$in"],
        json!([9])
    );
    assert!(
        CrudRequestInterceptor::prepare(
            &query,
            Some(&params),
            &options,
            CrudActions::ReadOne,
            None
        )
        .is_err()
    );
}

#[test]
fn invalid_input_and_public_error_bodies_match_the_crud_contract() {
    let options = CrudOptions::new(ModelOptions::new("Order")).into();
    for (name, value) in [
        ("s", "invalid json"),
        ("page", "-1"),
        ("sort", "id,sideways"),
    ] {
        let query = QueryMap::from_iter([(name.to_owned(), vec![value.to_owned()])]);
        assert!(
            CrudRequestInterceptor::prepare(&query, None, &options, CrudActions::ReadAll, None)
                .is_err()
        );
    }
    let bad = create_crud_bad_request_exception();
    let missing = create_crud_not_found_exception();
    assert_eq!((bad.status, missing.status), (400, 404));
    assert_eq!(
        serde_json::to_value(missing).unwrap(),
        json!({"code":"not-found", "key":"errors.common.notFound", "message":"Resource not found"})
    );
}

#[cfg(feature = "native-http")]
#[tokio::test]
async fn inherited_actions_select_the_repository_and_preserve_overrides() {
    use crud::{BaseCrudService, CrudHttpException, CrudRepository, NativeCrudService, PreparedCrudRequest};
    use serde_json::Value;

    struct Store;
    impl NativeCrudService for Store {
        async fn get_many(&self, _: PreparedCrudRequest) -> Result<Value, CrudHttpException> {
            Ok(json!([42]))
        }
    }
    struct Adapter(Store);
    impl BaseCrudService for Adapter {
        async fn repository(
            &self,
            action: CrudActions,
            _: &mut PreparedCrudRequest,
        ) -> Result<&dyn CrudRepository, CrudHttpException> {
            assert_eq!(action, CrudActions::ReadAll);
            Ok(&self.0)
        }

        fn present(&self, _: CrudActions, value: Value) -> Result<Value, CrudHttpException> {
            Ok(json!({ "items": value }))
        }

        async fn create_one(&self, _: PreparedCrudRequest, body: Value) -> Result<Value, CrudHttpException> {
            Ok(body)
        }
    }
    let adapter = Adapter(Store);
    let options = CrudOptions::new(ModelOptions::new("Item")).into();
    let request = |action| CrudRequestInterceptor::prepare(&QueryMap::new(), None, &options, action, None).unwrap();
    let rows = NativeCrudService::get_many(&adapter, request(CrudActions::ReadAll)).await.unwrap();
    assert_eq!(rows, json!({ "items": [42] }));
    let row = NativeCrudService::create_one(&adapter, request(CrudActions::CreateOne), json!(7)).await.unwrap();
    assert_eq!(row, json!(7));
}
