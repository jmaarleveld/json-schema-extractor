use std::collections::HashMap;


#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "derive", derive(serde::Serialize, serde::Deserialize))]
pub enum JsonValue {
    Object(HashMap<String, JsonValue>),
    Array(Vec<JsonValue>),
    String(String),
    Number(f64),
    Boolean(bool),
    Null,
}

#[cfg(feature = "derive")]
impl From<serde_json::Value> for JsonValue {
    fn from(value: serde_json::Value) -> Self {
        match value {
            serde_json::Value::Object(map) => {
                JsonValue::Object(map.into_iter().map(|(k, v)| (k, v.into())).collect())
            },
            serde_json::Value::Array(vec) => {
                JsonValue::Array(vec.into_iter().map(|v| v.into()).collect())
            },
            serde_json::Value::String(s) => JsonValue::String(s),
            serde_json::Value::Number(n) => JsonValue::Number(n.as_f64().unwrap()),
            serde_json::Value::Bool(b) => JsonValue::Boolean(b),
            serde_json::Value::Null => JsonValue::Null,
        }
    }
}
