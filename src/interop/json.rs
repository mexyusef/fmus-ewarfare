//! JSON interoperability module
//!
//! Provides functionality for working with JSON data formats.

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use serde::{Serialize, Deserialize};
use super::{InteropResult, InteropError};

/// Serialize data to a JSON string
pub fn to_string<T>(data: &T) -> InteropResult<String>
where
    T: Serialize,
{
    serde_json::to_string_pretty(data)
        .map_err(|e| InteropError::Serialization(e.to_string()))
}

/// Deserialize data from a JSON string
pub fn from_string<T>(json: &str) -> InteropResult<T>
where
    T: for<'de> Deserialize<'de>,
{
    serde_json::from_str(json)
        .map_err(|e| InteropError::Deserialization(e.to_string()))
}

/// Serialize data to a JSON file
pub fn to_file<T, P>(data: &T, path: P) -> InteropResult<()>
where
    T: Serialize,
    P: AsRef<Path>,
{
    let json = to_string(data)?;
    let mut file = File::create(path)?;
    file.write_all(json.as_bytes())?;
    Ok(())
}

/// Deserialize data from a JSON file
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

/// JSON options for serialization
#[derive(Debug, Clone)]
pub struct JsonOptions {
    /// Whether to pretty-print the JSON output
    pub pretty: bool,
    
    /// Whether to escape HTML special characters
    pub escape_html: bool,
    
    /// Indentation level (number of spaces)
    pub indent: usize,
}

impl Default for JsonOptions {
    fn default() -> Self {
        JsonOptions {
            pretty: true,
            escape_html: false,
            indent: 2,
        }
    }
}

/// Advanced serialize data to a JSON string with options
pub fn to_string_with_options<T>(data: &T, options: &JsonOptions) -> InteropResult<String>
where
    T: Serialize,
{
    if options.pretty {
        let indent = vec![b' '; options.indent];
        let formatter = serde_json::ser::PrettyFormatter::with_indent(&indent);
        let mut buf = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(&mut buf, formatter);
        
        data.serialize(&mut ser)
            .map_err(|e| InteropError::Serialization(e.to_string()))?;
        
        String::from_utf8(buf)
            .map_err(|e| InteropError::Other(e.to_string()))
    } else {
        serde_json::to_string(data)
            .map_err(|e| InteropError::Serialization(e.to_string()))
    }
} 