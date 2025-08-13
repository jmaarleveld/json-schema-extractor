use crate::schema::JsonSchema;


pub(super) fn merge_into_union(mut schemas: Vec<JsonSchema>, schema: JsonSchema) -> JsonSchema {
    if !schemas.iter().any(|x| x == &schema) {
        schemas.push(schema);
    }
    JsonSchema::Union(schemas)
}

pub(super) fn merge_unions(mut x: Vec<JsonSchema>, y: Vec<JsonSchema>) -> JsonSchema {
    for z in y {
        if !x.iter().any(|w| w == &z) {
            x.push(z);
        }
    }
    JsonSchema::Union(x)
}
