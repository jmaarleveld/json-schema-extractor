use std::collections::HashMap;
use crate::errors::PathResolvingError;
use crate::schema::JsonPath;
use super::conditional::Implication;
use super::value::JsonValue;


#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "derive", derive(serde::Serialize, serde::Deserialize))]
pub enum JsonSchema {
    // Raw JSON Types
    Object(HashMap<String, JsonSchema>),
    Array(Box<JsonSchema>),
    FixedArray(Vec<JsonSchema>),
    String,
    Number,
    Boolean,
    Null,

    // Complex Types
    Union(Vec<JsonSchema>),
    ImpliedBy{
        condition: Box<Implication>,
        options: Vec<(JsonValue, JsonSchema)>
    },
    Optional(Box<JsonSchema>),
    Unknown,    // eg. empty array
}

