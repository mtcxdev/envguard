use crate::parser::{valid_name, Environment};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ValueType {
    #[default]
    String,
    Integer,
    Boolean,
    Url,
}

fn required_default() -> bool {
    true
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    #[serde(default = "required_default")]
    pub required: bool,
    #[serde(rename = "type", default)]
    pub kind: ValueType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_length: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed: Option<Vec<String>>,
}

impl Default for Rule {
    fn default() -> Self {
        Self {
            required: true,
            kind: ValueType::String,
            min: None,
            max: None,
            min_length: None,
            allowed: None,
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Schema {
    pub variables: BTreeMap<String, Rule>,
}

impl Schema {
    pub fn parse(input: &str) -> Result<Self, String> {
        // Never return the TOML parser's raw error: it may contain input values.
        let schema: Self =
            toml::from_str(input).map_err(|_| "Invalid TOML schema".to_owned())?;
        for (name, rule) in &schema.variables {
            if !valid_name(name) {
                return Err("Invalid variable name in schema".to_owned());
            }
            if (rule.min.is_some() || rule.max.is_some()) && rule.kind != ValueType::Integer {
                return Err(format!("Integer bounds require integer type: {name}"));
            }
            if matches!((rule.min, rule.max), (Some(min), Some(max)) if min > max) {
                return Err(format!("Invalid integer bounds: {name}"));
            }
            if rule.allowed.as_ref().is_some_and(Vec::is_empty) {
                return Err(format!("Empty allowed list: {name}"));
            }
        }
        Ok(schema)
    }

    pub fn from_example(env: &Environment) -> Result<Self, String> {
        if !env.duplicates.is_empty() {
            return Err("Example contains duplicate variable names".to_owned());
        }
        Ok(Self {
            variables: env
                .values
                .keys()
                .map(|name| (name.clone(), Rule::default()))
                .collect(),
        })
    }
}
