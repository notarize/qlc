//! Deserialzing and handling introspection JSON
use serde::Deserialize;
use std::io::Read;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FieldType {
    pub kind: String,
    pub name: Option<String>,
    pub of_type: Option<Box<FieldType>>,
}

#[derive(Deserialize, Debug)]
pub struct Field {
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "type")]
    pub type_information: FieldType,
    #[serde(rename = "isDeprecated")]
    pub deprecated: Option<bool>,
}

#[derive(Deserialize, Debug)]
pub struct ComplexObjectDescription {
    pub name: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Type {
    pub kind: String,
    pub name: String,
    pub description: Option<String>,
    pub possible_types: Option<Vec<ComplexObjectDescription>>,
    pub input_fields: Option<Vec<Field>>,
    pub fields: Option<Vec<Field>>,
    pub enum_values: Option<Vec<ComplexObjectDescription>>,
}

#[derive(Deserialize, Debug)]
pub struct Schema {
    pub types: Vec<Type>,
}

impl Schema {
    pub fn try_from_reader(reader: impl Read) -> Result<Self, serde_json::Error> {
        let parsed: RawSchema = serde_json::from_reader(reader)?;
        Ok(parsed.data.schema)
    }
}

#[derive(Deserialize)]
struct Data {
    #[serde(rename = "__schema")]
    schema: Schema,
}

#[derive(Deserialize)]
struct RawSchema {
    data: Data,
}
