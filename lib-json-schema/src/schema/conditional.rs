use super::base::JsonSchema;
use super::value::JsonValue;

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "derive", derive(serde::Serialize, serde::Deserialize))]
pub enum Implication {
    External{label: String, schema: JsonSchema},
    Internal{field: JsonPath, value: JsonValue, schema: JsonSchema},
    Adjacent{field: JsonPath, value: JsonValue, schema: JsonSchema},

    // Advanced adjacency
    RootAdjacent{field: JsonPath, value: JsonValue, schema: JsonSchema},
}

pub enum TagType {
    External, Internal, Adjacent, RootAdjacent
}


#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "derive", derive(serde::Serialize, serde::Deserialize))]
pub enum JsonPath {
    Field(String, Box<JsonPath>),
    Index(usize, Box<JsonPath>),
    Array(Box<JsonPath>),
    Item,
}
