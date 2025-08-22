//! YAML interoperability module
//!
//! Provides functionality for working with YAML data formats.

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use serde::{Serialize, Deserialize};
use super::{InteropResult, InteropError};

/// Serialize data to a YAML string
pub fn to_string<T>(data: &T) -> InteropResult<String>
where
    T: Serialize,
{
    serde_yaml::to_string(data)
        .map_err(|e| InteropError::Serialization(e.to_string()))
}

/// Deserialize data from a YAML string
pub fn from_string<T>(yaml: &str) -> InteropResult<T>
where
    T: for<'de> Deserialize<'de>,
{
    serde_yaml::from_str(yaml)
        .map_err(|e| InteropError::Deserialization(e.to_string()))
}

/// Serialize data to a YAML file
pub fn to_file<T, P>(data: &T, path: P) -> InteropResult<()>
where
    T: Serialize,
    P: AsRef<Path>,
{
    let yaml = to_string(data)?;
    let mut file = File::create(path)?;
    file.write_all(yaml.as_bytes())?;
    Ok(())
}

/// Deserialize data from a YAML file
pub fn from_file<T, P>(path: P) -> InteropResult<T>
where
    T: for<'de> Deserialize<'de>,
    P: AsRef<Path>,
{
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    from_string(&contents)
}

/// YAML options for serialization
#[derive(Debug, Clone)]
pub struct YamlOptions {
    /// Whether to include document start marker
    pub include_document_marker: bool,
    
    /// Whether to use explicit string quotes
    pub use_explicit_string_quotes: bool,
}

impl Default for YamlOptions {
    fn default() -> Self {
        YamlOptions {
            include_document_marker: false,
            use_explicit_string_quotes: false,
        }
    }
}

/// Convert a YAML document to a JSON document
pub fn yaml_to_json<T>(yaml: &str) -> InteropResult<String>
where
    T: for<'de> Deserialize<'de> + Serialize,
{
    let parsed: T = from_string(yaml)?;
    super::json::to_string(&parsed)
}

/// Convert a JSON document to a YAML document
pub fn json_to_yaml<T>(json: &str) -> InteropResult<String>
where
    T: for<'de> Deserialize<'de> + Serialize,
{
    let parsed: T = super::json::from_string(json)?;
    to_string(&parsed)
} 