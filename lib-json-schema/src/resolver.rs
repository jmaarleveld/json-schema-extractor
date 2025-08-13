use crate::errors::PathResolvingError;
use crate::schema::{JsonPath, JsonSchema};

impl JsonSchema {
    pub(crate) fn resolve_path(&self, path: JsonPath) -> Result<&JsonSchema, PathResolvingError> {
        let resolver = PathResolver { path: &path, schema: self };
        resolver.resolve()
    }
}

struct PathResolver<'a, 'b> {
    path: &'a JsonPath,
    schema: &'b JsonSchema,
}

impl<'a, 'b> PathResolver<'a, 'b> {
    fn resolve(self) -> Result<&'b JsonSchema, PathResolvingError> {
        self.dispatch_resolve(self.schema, self.path)
    }

    fn dispatch_resolve(&self,
                        current: &'b JsonSchema,
                        path: &JsonPath) -> Result<&'b JsonSchema, PathResolvingError>
    {
        match path {
            JsonPath::Field(key, then) => self.resolve_object(current, key, then),
            JsonPath::Index(idx, then) => self.resolve_fixed_array(current, *idx, then),
            JsonPath::Array(then) => self.resolve_array(current, then),
            JsonPath::Item => Ok(current)
        }
    }

    fn resolve_object(&self,
                      current: &'b JsonSchema,
                      key: &String,
                      then: &JsonPath) -> Result<&'b JsonSchema, PathResolvingError>
    {
        if let JsonSchema::Object(mapping) = current {
            let item = mapping.get(key)
                .ok_or_else(|| PathResolvingError::OutOfTreeAccess {
                    stub: self.schema.clone(),
                    in_stub: current.clone(),
                    path: self.path.clone(),
                    detail: format!("No such property {key:?} in object")
                })?;
            self.dispatch_resolve(item, then)
        } else {
            Err(PathResolvingError::InvalidTreeType {
                stub: self.schema.clone(),
                in_stub: current.clone(),
                path: self.path.clone(),
                expected: String::from("Object")
            })
        }
    }

    fn resolve_array(&self,
                     current: &'b JsonSchema,
                     then: &JsonPath) -> Result<&'b JsonSchema, PathResolvingError>
    {
        if let JsonSchema::Array(item) = current {
            self.dispatch_resolve(item, then)
        } else {
            Err(PathResolvingError::InvalidTreeType {
                stub: self.schema.clone(),
                in_stub: current.clone(),
                path: self.path.clone(),
                expected: String::from("Array")
            })
        }
    }

    fn resolve_fixed_array(&self,
                           current: &'b JsonSchema,
                           index: usize,
                           then: &JsonPath) -> Result<&'b JsonSchema, PathResolvingError>
    {
        if let JsonSchema::FixedArray(items) = current {
            let item = items.get(index)
                .ok_or_else(|| PathResolvingError::OutOfTreeAccess {
                    stub: self.schema.clone(),
                    in_stub: current.clone(),
                    path: self.path.clone(),
                    detail: format!(
                        "Index {index} out of bounds for array of length {}",
                        items.len()
                    )
                })?;
            self.dispatch_resolve(item, then)
        } else {
            Err(PathResolvingError::InvalidTreeType {
                stub: self.schema.clone(),
                in_stub: current.clone(),
                path: self.path.clone(),
                expected: String::from("Fixed array")
            })
        }
    }
}