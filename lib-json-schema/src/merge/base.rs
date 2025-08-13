use std::collections::{HashMap, HashSet};

use crate::schema::JsonSchema;

use super::union::*;


type ObjMap = HashMap<String, JsonSchema>;


pub fn merge_schemas(a: JsonSchema, b: JsonSchema) -> JsonSchema {
    match (a, b) {
        // Trivial type equality
        (JsonSchema::Number, JsonSchema::Number) => JsonSchema::Number,
        (JsonSchema::Boolean, JsonSchema::Boolean) => JsonSchema::Boolean,
        (JsonSchema::String, JsonSchema::String) => JsonSchema::String,
        (JsonSchema::Null, JsonSchema::Null) => JsonSchema::Null,
        (JsonSchema::Unknown, JsonSchema::Unknown) => JsonSchema::Unknown,

        // Container Types
        (JsonSchema::Array(x), JsonSchema::Array(y)) => JsonSchema::Array(
            Box::new(merge_schemas(*x, *y))
        ),
        (JsonSchema::Object(x), JsonSchema::Object(y)) => {
            JsonSchema::Object(merge_objects(x, y))
        },

        // Resolution of unknown types
        (JsonSchema::Unknown, y) => y,
        (x, JsonSchema::Unknown) => x,

        // Optional Types
        (JsonSchema::Optional(x), JsonSchema::Optional(y)) => {
            JsonSchema::Optional(Box::new(merge_schemas(*x, *y)))
        },
        (JsonSchema::Optional(x), y) => {
            JsonSchema::Optional(Box::new(merge_schemas(*x, y)))
        },
        (x, JsonSchema::Optional(y)) => {
            JsonSchema::Optional(Box::new(merge_schemas(x, *y)))
        }

        // Union Types
        (JsonSchema::Union(x), JsonSchema::Union(y)) => merge_unions(x, y),
        (JsonSchema::Union(x), y) => merge_into_union(x, y),
        (x, JsonSchema::Union(y)) => merge_into_union(y, x),

        // Wildcard -- union
        (x, y) => JsonSchema::Union(vec![x, y]),
    }
}


fn merge_objects(mut a: ObjMap, mut b: ObjMap) -> ObjMap {
    let mut fields = HashMap::new();
    let keys_a = a.keys().into_iter().collect::<HashSet<_>>();
    let keys_b = b.keys().into_iter().collect::<HashSet<_>>();

    // Common keys
    for key in (&keys_a & &keys_b).into_iter().cloned().collect::<HashSet<_>>() {
        let merged = merge_schemas(
            a.remove(&key).unwrap(), b.remove(&key).unwrap()
        );
        fields.insert(key, merged);
    }

    for mapping in [a, b] {
        for (key, value) in mapping {
            fields.insert(key, propagate_optional(value));
        }
    }

    fields
}

fn propagate_optional(v: JsonSchema) -> JsonSchema {
    match v {
        // Prevent nesting of optionals
        JsonSchema::Optional(inner) => JsonSchema::Optional(inner),

        // Optional<ImpliedBy> => ImpliedBy<Optional>
        JsonSchema::ImpliedBy { condition, options } => {
            JsonSchema::ImpliedBy {
                condition,
                schema: Box::new(propagate_optional(*schema))
            }
        }

        // Wrap in Optional
        x => JsonSchema::Optional(Box::new(x)),
    }
}