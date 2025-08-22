//! Data loader implementation
//!
//! This module provides the core data loading functionality for YAML and JSON files.

use super::{DataError, DataConfig, PlatformDatabase, EWSystemDatabase, DoctrineDatabase};
use std::fs;
use std::path::Path;
use serde::de::DeserializeOwned;

/// Data loader for various file formats
#[derive(Debug, Clone)]
pub struct DataLoader {
    /// Configuration for data loading
    config: DataConfig,
}

impl DataLoader {
    /// Create a new data loader with default configuration
    pub fn new() -> Self {
        DataLoader {
            config: DataConfig::default(),
        }
    }
    
    /// Create a new data loader with custom configuration
    pub fn with_config(config: DataConfig) -> Self {
        DataLoader { config }
    }
    
    /// Load platforms from a directory
    pub fn load_platforms(&self, dir_path: &Path) -> Result<PlatformDatabase, DataError> {
        let mut database = PlatformDatabase::new();
        
        if !dir_path.exists() {
            return Ok(database);
        }
        
        for entry in fs::read_dir(dir_path)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() && self.is_supported_format(&path) {
                match self.load_platforms_from_file(&path) {
                    Ok(platforms) => {
                        for platform in platforms {
                            database.add_platform(platform);
                        }
                    }
                    Err(e) => {
                        eprintln!("Warning: Failed to load platforms from {:?}: {}", path, e);
                    }
                }
            }
        }
        
        Ok(database)
    }
    
    /// Load EW systems from a directory
    pub fn load_ew_systems(&self, dir_path: &Path) -> Result<EWSystemDatabase, DataError> {
        let mut database = EWSystemDatabase::new();
        
        if !dir_path.exists() {
            return Ok(database);
        }
        
        for entry in fs::read_dir(dir_path)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() && self.is_supported_format(&path) {
                match self.load_ew_systems_from_file(&path) {
                    Ok(systems) => {
                        for system in systems {
                            database.add_system(system);
                        }
                    }
                    Err(e) => {
                        eprintln!("Warning: Failed to load EW systems from {:?}: {}", path, e);
                    }
                }
            }
        }
        
        Ok(database)
    }
    
    /// Load doctrines from a directory
    pub fn load_doctrines(&self, dir_path: &Path) -> Result<DoctrineDatabase, DataError> {
        let mut database = DoctrineDatabase::new();
        
        if !dir_path.exists() {
            return Ok(database);
        }
        
        for entry in fs::read_dir(dir_path)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() && self.is_supported_format(&path) {
                match self.load_doctrines_from_file(&path) {
                    Ok(doctrines) => {
                        for doctrine in doctrines {
                            database.add_doctrine(doctrine);
                        }
                    }
                    Err(e) => {
                        eprintln!("Warning: Failed to load doctrines from {:?}: {}", path, e);
                    }
                }
            }
        }
        
        Ok(database)
    }
    
    /// Load platforms from a single file
    fn load_platforms_from_file(&self, file_path: &Path) -> Result<Vec<crate::platform::Platform>, DataError> {
        let content = fs::read_to_string(file_path)?;
        
        match file_path.extension().and_then(|s| s.to_str()) {
            Some("yaml") | Some("yml") => {
                let platforms: Vec<crate::platform::Platform> = serde_yaml::from_str(&content)?;
                Ok(platforms)
            }
            Some("json") => {
                let platforms: Vec<crate::platform::Platform> = serde_json::from_str(&content)?;
                Ok(platforms)
            }
            _ => Err(DataError::InvalidFormat(format!("Unsupported file format: {:?}", file_path))),
        }
    }
    
    /// Load EW systems from a single file
    fn load_ew_systems_from_file(&self, file_path: &Path) -> Result<Vec<crate::ew::system::EWSystem>, DataError> {
        let content = fs::read_to_string(file_path)?;
        
        match file_path.extension().and_then(|s| s.to_str()) {
            Some("yaml") | Some("yml") => {
                let systems: Vec<crate::ew::system::EWSystem> = serde_yaml::from_str(&content)?;
                Ok(systems)
            }
            Some("json") => {
                let systems: Vec<crate::ew::system::EWSystem> = serde_json::from_str(&content)?;
                Ok(systems)
            }
            _ => Err(DataError::InvalidFormat(format!("Unsupported file format: {:?}", file_path))),
        }
    }
    
    /// Load doctrines from a single file
    fn load_doctrines_from_file(&self, file_path: &Path) -> Result<Vec<crate::doctrine::Doctrine>, DataError> {
        let content = fs::read_to_string(file_path)?;
        
        match file_path.extension().and_then(|s| s.to_str()) {
            Some("yaml") | Some("yml") => {
                let doctrines: Vec<crate::doctrine::Doctrine> = serde_yaml::from_str(&content)?;
                Ok(doctrines)
            }
            Some("json") => {
                let doctrines: Vec<crate::doctrine::Doctrine> = serde_json::from_str(&content)?;
                Ok(doctrines)
            }
            _ => Err(DataError::InvalidFormat(format!("Unsupported file format: {:?}", file_path))),
        }
    }
    
    /// Check if a file format is supported
    fn is_supported_format(&self, file_path: &Path) -> bool {
        if let Some(extension) = file_path.extension().and_then(|s| s.to_str()) {
            self.config.supported_formats.contains(&extension.to_lowercase())
        } else {
            false
        }
    }
    
    /// Load any deserializable type from a file
    pub fn load_from_file<T: DeserializeOwned>(&self, file_path: &Path) -> Result<T, DataError> {
        let content = fs::read_to_string(file_path)?;
        
        match file_path.extension().and_then(|s| s.to_str()) {
            Some("yaml") | Some("yml") => {
                let data: T = serde_yaml::from_str(&content)?;
                Ok(data)
            }
            Some("json") => {
                let data: T = serde_json::from_str(&content)?;
                Ok(data)
            }
            _ => Err(DataError::InvalidFormat(format!("Unsupported file format: {:?}", file_path))),
        }
    }
    
    /// Validate loaded data (placeholder for future implementation)
    fn validate_data<T>(&self, _data: &T) -> Result<(), DataError> {
        // TODO: Implement data validation logic
        Ok(())
    }
}

impl Default for DataLoader {
    fn default() -> Self {
        Self::new()
    }
}
