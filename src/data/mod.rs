//! Data loading and management module
//!
//! This module provides functionality for loading platform data, EW systems,
//! and doctrine from YAML files and other data sources.

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use crate::platform::Platform;
use crate::ew::system::EWSystem;
use crate::doctrine::Doctrine;

pub mod loader;
pub mod platform_data;
pub mod ew_data;
pub mod doctrine_data;

pub use loader::DataLoader;
pub use platform_data::PlatformDatabase;
pub use ew_data::EWSystemDatabase;
pub use doctrine_data::DoctrineDatabase;

/// Main data manager for the fmus-ewarfare library
#[derive(Debug, Clone)]
pub struct DataManager {
    /// Platform database
    pub platforms: PlatformDatabase,
    
    /// EW systems database
    pub ew_systems: EWSystemDatabase,
    
    /// Doctrine database
    pub doctrines: DoctrineDatabase,
    
    /// Data loader instance
    loader: DataLoader,
}

impl DataManager {
    /// Create a new data manager
    pub fn new() -> Self {
        DataManager {
            platforms: PlatformDatabase::new(),
            ew_systems: EWSystemDatabase::new(),
            doctrines: DoctrineDatabase::new(),
            loader: DataLoader::new(),
        }
    }
    
    /// Load all data from the default data directory
    pub fn load_default_data(&mut self) -> Result<(), DataError> {
        self.load_from_directory("data")?;
        Ok(())
    }
    
    /// Load data from a specific directory
    pub fn load_from_directory(&mut self, dir_path: impl AsRef<Path>) -> Result<(), DataError> {
        let dir_path = dir_path.as_ref();
        
        // Load platforms
        let platforms_path = dir_path.join("platforms");
        if platforms_path.exists() {
            self.platforms = self.loader.load_platforms(&platforms_path)?;
        }
        
        // Load EW systems
        let ew_systems_path = dir_path.join("ew_systems");
        if ew_systems_path.exists() {
            self.ew_systems = self.loader.load_ew_systems(&ew_systems_path)?;
        }
        
        // Load doctrines
        let doctrines_path = dir_path.join("doctrines");
        if doctrines_path.exists() {
            self.doctrines = self.loader.load_doctrines(&doctrines_path)?;
        }
        
        Ok(())
    }
    
    /// Get a platform by name
    pub fn get_platform(&self, name: &str) -> Option<&Platform> {
        self.platforms.get_platform(name)
    }
    
    /// Get an EW system by name
    pub fn get_ew_system(&self, name: &str) -> Option<&EWSystem> {
        self.ew_systems.get_system(name)
    }
    
    /// Get a doctrine by name
    pub fn get_doctrine(&self, name: &str) -> Option<&Doctrine> {
        self.doctrines.get_doctrine(name)
    }
    
    /// List all available platforms
    pub fn list_platforms(&self) -> Vec<&str> {
        self.platforms.list_platforms()
    }
    
    /// List all available EW systems
    pub fn list_ew_systems(&self) -> Vec<&str> {
        self.ew_systems.list_systems()
    }
    
    /// List all available doctrines
    pub fn list_doctrines(&self) -> Vec<&str> {
        self.doctrines.list_doctrines()
    }
    
    /// Search platforms by criteria
    pub fn search_platforms(&self, criteria: &PlatformSearchCriteria) -> Vec<&Platform> {
        self.platforms.search(criteria)
    }
    
    /// Search EW systems by criteria
    pub fn search_ew_systems(&self, criteria: &EWSystemSearchCriteria) -> Vec<&EWSystem> {
        self.ew_systems.search(criteria)
    }
}

/// Search criteria for platforms
#[derive(Debug, Clone, Default)]
pub struct PlatformSearchCriteria {
    /// Platform type filter
    pub platform_type: Option<String>,
    
    /// Country filter
    pub country: Option<String>,
    
    /// Minimum payload capacity
    pub min_payload_kg: Option<f64>,
    
    /// Maximum payload capacity
    pub max_payload_kg: Option<f64>,
    
    /// Minimum power availability
    pub min_power_kw: Option<f64>,
    
    /// Maximum power availability
    pub max_power_kw: Option<f64>,
    
    /// Minimum range
    pub min_range_km: Option<f64>,
    
    /// Maximum range
    pub max_range_km: Option<f64>,
}

/// Search criteria for EW systems
#[derive(Debug, Clone, Default)]
pub struct EWSystemSearchCriteria {
    /// System type filter
    pub system_type: Option<String>,
    
    /// Capability type filter
    pub capability_type: Option<String>,
    
    /// Minimum frequency range
    pub min_frequency_hz: Option<f64>,
    
    /// Maximum frequency range
    pub max_frequency_hz: Option<f64>,
    
    /// Minimum power output
    pub min_power_watts: Option<f64>,
    
    /// Maximum power output
    pub max_power_watts: Option<f64>,
    
    /// Platform compatibility
    pub compatible_platform: Option<String>,
}

/// Errors that can occur during data loading
#[derive(Debug, thiserror::Error)]
pub enum DataError {
    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    /// YAML parsing error
    #[error("YAML parsing error: {0}")]
    Yaml(#[from] serde_yaml::Error),
    
    /// JSON parsing error
    #[error("JSON parsing error: {0}")]
    Json(#[from] serde_json::Error),
    
    /// Data validation error
    #[error("Data validation error: {0}")]
    Validation(String),
    
    /// File not found error
    #[error("File not found: {0}")]
    FileNotFound(String),
    
    /// Invalid data format
    #[error("Invalid data format: {0}")]
    InvalidFormat(String),
}

/// Configuration for data loading
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataConfig {
    /// Data directory path
    pub data_directory: String,
    
    /// Whether to validate data on load
    pub validate_on_load: bool,
    
    /// Whether to cache loaded data
    pub enable_caching: bool,
    
    /// Maximum cache size in MB
    pub max_cache_size_mb: usize,
    
    /// Supported file formats
    pub supported_formats: Vec<String>,
}

impl Default for DataConfig {
    fn default() -> Self {
        DataConfig {
            data_directory: "data".to_string(),
            validate_on_load: true,
            enable_caching: true,
            max_cache_size_mb: 100,
            supported_formats: vec![
                "yaml".to_string(),
                "yml".to_string(),
                "json".to_string(),
            ],
        }
    }
}

impl Default for DataManager {
    fn default() -> Self {
        Self::new()
    }
}
