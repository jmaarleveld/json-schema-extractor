use crate::schema::*;


pub fn extract_schema(value: &JsonValue) -> JsonSchema {
    match value {
        JsonValue::Object(fields) => JsonSchema::Object(
            fields.iter().map(|(k, v)| (k.clone(), extract_schema(v))).collect(),
        ),
        JsonValue::Array(items) => match items.first() {
            Some(item) => JsonSchema::Array(Box::new(extract_schema(&item))),
            None => JsonSchema::Array(Box::new(JsonSchema::Unknown)),
        },
        JsonValue::String(_) => JsonSchema::String,
        JsonValue::Number(_) => JsonSchema::Number,
        JsonValue::Boolean(_) => JsonSchema::Boolean,
        JsonValue::Null => JsonSchema::Null,
    }
}


pub fn extract_schema_from_serde_json(value: &serde_json::Value) -> JsonSchema {
    match value {
        serde_json::Value::Object(fields) => JsonSchema::Object(
            fields.iter().map(|(k, v)|
                (k.clone(), extract_schema_from_serde_json(v))
            ).collect(),
        ),
        serde_json::Value::Array(items) => match items.first() {
            Some(item) => JsonSchema::Array(
                Box::new(extract_schema_from_serde_json(item))
            ),
            None => JsonSchema::Array(Box::new(JsonSchema::Unknown)),
        },
        serde_json::Value::String(_) => JsonSchema::String,
        serde_json::Value::Number(_) => JsonSchema::Number,
        serde_json::Value::Bool(_) => JsonSchema::Boolean,
        serde_json::Value::Null => JsonSchema::Null,
    }
}
