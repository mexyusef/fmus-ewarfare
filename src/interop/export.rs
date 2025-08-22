//! Export module for interoperability
//!
//! Provides functionality for exporting data to various formats.

use std::path::Path;
use serde::Serialize;
use super::{DataFormat, InteropResult, InteropError, detect_format_from_extension};

/// Options for exporting data
#[derive(Debug, Clone)]
pub struct ExportOptions {
    /// Format to export to
    pub format: Option<DataFormat>,
    
    /// Whether to pretty-print the output
    pub pretty: bool,
    
    /// Additional format-specific options
    pub format_options: FormatOptions,
}

/// Format-specific options for exporting
#[derive(Debug, Clone)]
pub enum FormatOptions {
    /// JSON options
    Json(super::json::JsonOptions),
    
    /// YAML options
    Yaml(super::yaml::YamlOptions),
    
    /// No specific options
    None,
}

impl Default for ExportOptions {
    fn default() -> Self {
        ExportOptions {
            format: None,
            pretty: true,
            format_options: FormatOptions::None,
        }
    }
}

impl ExportOptions {
    /// Create export options with JSON format
    pub fn json() -> Self {
        ExportOptions {
            format: Some(DataFormat::JSON),
            pretty: true,
            format_options: FormatOptions::Json(super::json::JsonOptions::default()),
        }
    }
    
    /// Create export options with YAML format
    pub fn yaml() -> Self {
        ExportOptions {
            format: Some(DataFormat::YAML),
            pretty: true,
            format_options: FormatOptions::Yaml(super::yaml::YamlOptions::default()),
        }
    }
}

/// Export data to a file
pub fn export_to_file<T, P>(data: &T, path: P, options: &ExportOptions) -> InteropResult<()>
where
    T: Serialize,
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
    
    // Export based on format
    match format {
        DataFormat::JSON => {
            if let FormatOptions::Json(json_options) = &options.format_options {
                let json = super::json::to_string_with_options(data, json_options)?;
                std::fs::write(path, json)?;
                Ok(())
            } else {
                super::json::to_file(data, path)
            }
        },
        DataFormat::YAML => super::yaml::to_file(data, path),
        DataFormat::CSV => Err(InteropError::UnsupportedFormat("CSV export not yet implemented".to_string())),
        DataFormat::XML => Err(InteropError::UnsupportedFormat("XML export not yet implemented".to_string())),
    }
}

/// Export data to a string
pub fn export_to_string<T>(data: &T, format: DataFormat, options: &ExportOptions) -> InteropResult<String>
where
    T: Serialize,
{
    match format {
        DataFormat::JSON => {
            if let FormatOptions::Json(json_options) = &options.format_options {
                super::json::to_string_with_options(data, json_options)
            } else {
                super::json::to_string(data)
            }
        },
        DataFormat::YAML => super::yaml::to_string(data),
        DataFormat::CSV => Err(InteropError::UnsupportedFormat("CSV export not yet implemented".to_string())),
        DataFormat::XML => Err(InteropError::UnsupportedFormat("XML export not yet implemented".to_string())),
    }
} 