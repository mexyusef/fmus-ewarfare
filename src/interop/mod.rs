//! Interoperability module
//!
//! This module provides types and functionality for interoperability with
//! other systems and data formats.

pub mod json;
pub mod yaml;
pub mod import;
pub mod export;

pub use import::ImportOptions;
pub use export::ExportOptions;

/// Supported data formats for interop
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataFormat {
    /// JSON format
    JSON,
    
    /// YAML format
    YAML,
    
    /// CSV format
    CSV,
    
    /// XML format
    XML,
}

/// Error type for interoperability operations
#[derive(Debug)]
pub enum InteropError {
    /// IO error
    IO(std::io::Error),
    
    /// Serialization error
    Serialization(String),
    
    /// Deserialization error
    Deserialization(String),
    
    /// Format not supported
    UnsupportedFormat(String),
    
    /// Generic error
    Other(String),
}

impl From<std::io::Error> for InteropError {
    fn from(error: std::io::Error) -> Self {
        InteropError::IO(error)
    }
}

impl From<serde_json::Error> for InteropError {
    fn from(error: serde_json::Error) -> Self {
        InteropError::Serialization(error.to_string())
    }
}

impl From<serde_yaml::Error> for InteropError {
    fn from(error: serde_yaml::Error) -> Self {
        InteropError::Serialization(error.to_string())
    }
}

impl std::fmt::Display for InteropError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InteropError::IO(err) => write!(f, "IO error: {}", err),
            InteropError::Serialization(err) => write!(f, "Serialization error: {}", err),
            InteropError::Deserialization(err) => write!(f, "Deserialization error: {}", err),
            InteropError::UnsupportedFormat(format) => write!(f, "Unsupported format: {}", format),
            InteropError::Other(err) => write!(f, "Error: {}", err),
        }
    }
}

impl std::error::Error for InteropError {}

/// Result type for interoperability operations
pub type InteropResult<T> = Result<T, InteropError>;

/// Convert a data format to its file extension
pub fn format_to_extension(format: DataFormat) -> &'static str {
    match format {
        DataFormat::JSON => "json",
        DataFormat::YAML => "yaml",
        DataFormat::CSV => "csv",
        DataFormat::XML => "xml",
    }
}

/// Try to detect the data format from a file extension
pub fn detect_format_from_extension(extension: &str) -> Option<DataFormat> {
    match extension.to_lowercase().as_str() {
        "json" => Some(DataFormat::JSON),
        "yaml" | "yml" => Some(DataFormat::YAML),
        "csv" => Some(DataFormat::CSV),
        "xml" => Some(DataFormat::XML),
        _ => None,
    }
} 