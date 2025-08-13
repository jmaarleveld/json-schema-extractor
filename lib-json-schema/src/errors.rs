use crate::schema::{JsonPath, JsonSchema};

error_set::error_set!{
    LibJsonSchemaError = PathResolvingError;

    PathResolvingError = {
        #[
            display(
                r#"Attempting to access schema stub element not present in tree.

                Full sub schema:
                {stub:?}
                
                ===== Details =====

                Offending element:
                {in_stub:?}

                Offending path: {path:?}
                
                Errror: {detail}
                "#
            )
        ]
        OutOfTreeAccess{
            stub: JsonSchema,
            in_stub: JsonSchema,
            path: JsonPath,
            detail: String
        },
        
        #[
            display(
                r#"Encountered JSON type does not match path spec.

                Full sub schema:
                {stub:?}
                
                ===== Details =====

                Offending element:
                {in_stub:?}

                Offending path: {path:?}
                
                Expected type: {expected}
                "#
            )
        ]
        InvalidTreeType{
            stub: JsonSchema,
            in_stub: JsonSchema,
            path: JsonPath,
            expected: String
        }
    };
}
