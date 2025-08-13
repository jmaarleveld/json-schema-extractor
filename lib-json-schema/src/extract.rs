mod simple;
mod guided;

pub use simple::extract_schema;

#[cfg(feature = "derive")]
pub use simple::extract_schema_from_serde_json;