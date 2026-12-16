#![allow(dead_code)]
#![allow(non_snake_case)]

use crud::{BaseRouteName, Crud, CrudAuth, CrudRoutes, R};

struct UserEntity;

#[Crud(model = UserEntity, target = "UserController", validation = true, limit = 10, max_limit = 50, always_paginate = true)]
#[CrudAuth(target = "UserController", property = "user")]
struct UserController;

#[CrudRoutes]
impl UserController {
    #[Override("getOneBase")]
    #[ParsedRequest(0)]
    #[FeatureAction("Read-One")]
    fn get_one(&self) {}

    #[ParsedBody(1)]
    fn create_one(&self) {}
}

#[test]
fn crud_macro_registers_controller_metadata() {
    R::reset();

    use crud::override_route;
    override_route("InferenceProbe", "get_many_base", None);
    override_route("InferenceProbe", "getOne", None);
    override_route("InferenceProbe", "unrelated_handler", None);
    override_route(
        "InferenceProbe",
        "custom",
        Some(BaseRouteName::DeleteOneBase),
    );
    assert_eq!(
        R::get_override_route("InferenceProbe", "get_many_base"),
        Some(BaseRouteName::GetManyBase)
    );
    assert_eq!(
        R::get_override_route("InferenceProbe", "getOne"),
        Some(BaseRouteName::GetOneBase)
    );
    assert_eq!(
        R::get_override_route("InferenceProbe", "unrelated_handler"),
        None
    );
    assert_eq!(
        R::get_override_route("InferenceProbe", "custom"),
        Some(BaseRouteName::DeleteOneBase)
    );

    UserController::register_crud_metadata();
    UserController::register_crud_auth_metadata();
    UserController::register_crud_routes_metadata();

    let options = R::get_crud_options("UserController").expect("crud options");
    assert!(options.validation.unwrap());
    assert_eq!(options.model.type_name, std::any::type_name::<UserEntity>());
    assert_eq!(options.query.limit, Some(10));
    assert_eq!(options.query.max_limit, Some(50));
    assert!(options.query.always_paginate);

    let auth = R::get_crud_auth_options("UserController").expect("crud auth");
    assert_eq!(auth.property.as_deref(), Some("user"));

    assert_eq!(
        R::get_override_route(std::any::type_name::<UserController>(), "get_one"),
        Some(BaseRouteName::GetOneBase)
    );
    assert_eq!(
        R::get_action(std::any::type_name::<UserController>(), "get_one").map(|one| one.as_str()),
        Some("Read-One")
    );
    assert_eq!(
        R::get_parsed_body(std::any::type_name::<UserController>(), "create_one"),
        Some(1)
    );
    assert!(!R::get_route_args(std::any::type_name::<UserController>(), "get_one").is_empty());
}
