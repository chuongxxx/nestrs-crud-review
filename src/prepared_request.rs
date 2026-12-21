use crate::PreparedCrudRequest;
use crud_request::{Pagination, RequestQueryException};
use serde_json::Value;

impl PreparedCrudRequest {
    /// Apply the resource's configured limit and maxLimit to the parsed query.
    pub fn pagination(&self) -> Result<Pagination, RequestQueryException> {
        self.parsed
            .pagination(self.options.query.limit, self.options.query.max_limit)
    }

    /// Resolve one enabled primary route parameter. For a composite key,
    /// use parsed.param(field) for each field explicitly.
    pub fn primary_param(&self) -> Result<&Value, RequestQueryException> {
        let mut primary = self
            .options
            .params
            .iter()
            .filter(|(_, p)| p.primary && !p.disabled);
        let Some((name, param)) = primary.next() else {
            return Err(RequestQueryException::new(
                "No primary parameter configured",
            ));
        };
        if primary.next().is_some() {
            return Err(RequestQueryException::new(
                "Expected a single primary parameter",
            ));
        }
        self.parsed
            .param(param.resolved_field(name))
            .ok_or_else(|| RequestQueryException::new("Missing primary parameter"))
    }

    /// Read a string key, such as an already validated UUID.
    pub fn primary_str(&self) -> Result<&str, RequestQueryException> {
        self.primary_param()?
            .as_str()
            .ok_or_else(|| RequestQueryException::new("Expected a string primary parameter"))
    }
}

#[cfg(feature = "dto-validation")]
mod dto {
    use crate::Validation;
    use class_validator::Validate;
    use serde::de::DeserializeOwned;
    use serde_json::Value;

    impl Validation {
        /// Deserialize and validate a JSON body received by a native CRUD service.
        pub fn validate_body<T: DeserializeOwned + Validate>(body: Value) -> Result<T, String> {
            let dto = serde_json::from_value(body).map_err(|_| "Invalid JSON body")?;
            validated(dto)
        }

        /// Apply class-transformer metadata before running class-validator.
        pub fn transform_body<T: DeserializeOwned + Validate + Default + 'static>(
            body: Value,
        ) -> Result<T, String> {
            let dto =
                class_transformer::plainToInstance(body, None).map_err(|_| "Invalid JSON body")?;
            validated(dto)
        }
    }

    fn validated<T: Validate>(dto: T) -> Result<T, String> {
        dto.validate().map_err(|errors| {
            errors
                .into_iter()
                .map(|error| error.message)
                .collect::<Vec<_>>()
                .join(", ")
        })?;
        Ok(dto)
    }

    #[cfg(test)]
    #[test]
    fn both_paths_enforce_dto_constraints() {
        #[derive(Default, serde::Deserialize, class_validator::Validate)]
        struct Body {
            #[validate(MinLength(2))]
            name: String,
        }
        for decode in [
            Validation::validate_body::<Body>,
            Validation::transform_body::<Body>,
        ] {
            assert!(decode(serde_json::json!({"name":"a"})).is_err());
            assert_eq!(decode(serde_json::json!({"name":"ok"})).unwrap().name, "ok");
        }
        assert!(Validation::validate_body::<Body>(Value::Null).is_err());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ParamOption;
    use serde_json::json;

    #[test]
    fn route_key_respects_field_alias_and_excludes_query_filters() {
        let mut req = PreparedCrudRequest {
            parsed: Default::default(),
            options: Default::default(),
        };
        let key = ParamOption {
            primary: true,
            field: Some("item_id".into()),
            ..Default::default()
        };
        req.options.params.insert("id".into(), key.clone());
        req.parsed.search = Some(json!({"item_id":"client"}));
        assert!(req.primary_param().is_err());
        req.parsed.paramsFilter.push(
            serde_json::from_value(json!({"field":"item_id","operator":"$eq","value":"route"}))
                .unwrap(),
        );
        assert_eq!(req.primary_str().unwrap(), "route");
        req.options.params.insert("other".into(), key);
        assert!(req.primary_param().is_err());
        req.options.params["other"].disabled = true;
        assert_eq!(req.primary_str().unwrap(), "route");
        req.options.params["id"].disabled = true;
        assert!(req.primary_param().is_err());
    }

    #[test]
    fn pagination_honors_resource_limits() {
        let mut req = PreparedCrudRequest {
            parsed: Default::default(),
            options: Default::default(),
        };
        req.options.query.limit = Some(10);
        req.options.query.max_limit = Some(25);
        req.parsed.page = Some(3.0);
        assert_eq!(req.pagination().unwrap().offset, 20);
        req.parsed.limit = Some(50.0);
        assert_eq!(req.pagination().unwrap().offset, 50);
    }
}
