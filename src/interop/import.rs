//! Import module for interoperability
//!
//! Provides functionality for importing data from various formats.

use std::path::Path;
use serde::Deserialize;
use super::{DataFormat, InteropResult, InteropError, detect_format_from_extension};

/// Options for importing data
#[derive(Debug, Clone)]
pub struct ImportOptions {
    /// Format to import from
    pub format: Option<DataFormat>,
    
    /// Whether to validate the imported data
    pub validate: bool,
    
    /// Whether to handle errors strictly
    pub strict: bool,
}

impl Default for ImportOptions {
    fn default() -> Self {
        ImportOptions {
            format: None,
            validate: true,
            strict: true,
        }
    }
}

/// Import data from a file
pub fn import_from_file<T, P>(path: P, options: &ImportOptions) -> InteropResult<T>
where
    T: for<'de> Deserialize<'de>,
    P: AsRef<Path>,
{
    let path = path.as_ref();
    
    // Determine the format
    let format = match options.format {
        Some(format) => format,
        None => {
            let extension = path.extension()
                .and_then(|ext| ext.to_str())
                .ok_or_else(|| InteropError::Other("Could not determine file extension".to_string()))?;
            
            detect_format_from_extension(extension)
                .ok_or_else(|| InteropError::UnsupportedFormat(extension.to_string()))?
        }
    };
    
    // Import based on format
    match format {
        DataFormat::JSON => super::json::from_file(path),
        DataFormat::YAML => super::yaml::from_file(path),
        DataFormat::CSV => Err(InteropError::UnsupportedFormat("CSV import not yet implemented".to_string())),
        DataFormat::XML => Err(InteropError::UnsupportedFormat("XML import not yet implemented".to_string())),
    }
}

/// Import data from a string
pub fn import_from_string<T>(data: &str, format: DataFormat) -> InteropResult<T>
where
    T: for<'de> Deserialize<'de>,
{
    match format {
        DataFormat::JSON => super::json::from_string(data),
        DataFormat::YAML => super::yaml::from_string(data),
        DataFormat::CSV => Err(InteropError::UnsupportedFormat("CSV import not yet implemented".to_string())),
        DataFormat::XML => Err(InteropError::UnsupportedFormat("XML import not yet implemented".to_string())),
    }
}

/// Validate imported data
pub fn validate<T, F>(data: &T, validator: F) -> InteropResult<()>
where
    F: FnOnce(&T) -> Result<(), String>,
{
    validator(data)
        .map_err(|e| InteropError::Other(format!("Validation error: {}", e)))
} 