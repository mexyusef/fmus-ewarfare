//! Platform database implementation
//!
//! This module provides a database for storing and querying platform data.

use std::collections::HashMap;
use crate::platform::Platform;
use super::{PlatformSearchCriteria};

/// Database for storing platform data
#[derive(Debug, Clone)]
pub struct PlatformDatabase {
    /// Platforms indexed by name
    platforms: HashMap<String, Platform>,
    
    /// Platforms indexed by type
    by_type: HashMap<String, Vec<String>>,
    
    /// Platforms indexed by country
    by_country: HashMap<String, Vec<String>>,
}

impl PlatformDatabase {
    /// Create a new platform database
    pub fn new() -> Self {
        PlatformDatabase {
            platforms: HashMap::new(),
            by_type: HashMap::new(),
            by_country: HashMap::new(),
        }
    }
    
    /// Add a platform to the database
    pub fn add_platform(&mut self, platform: Platform) {
        let name = platform.name().to_string();
        let country = platform.country().to_string();
        let platform_type = self.get_platform_type(&platform);
        
        // Add to type index
        self.by_type.entry(platform_type.clone()).or_insert_with(Vec::new).push(name.clone());
        
        // Add to country index
        self.by_country.entry(country).or_insert_with(Vec::new).push(name.clone());
        
        // Add to main storage
        self.platforms.insert(name, platform);
    }
    
    /// Get a platform by name
    pub fn get_platform(&self, name: &str) -> Option<&Platform> {
        self.platforms.get(name)
    }
    
    /// List all platform names
    pub fn list_platforms(&self) -> Vec<&str> {
        self.platforms.keys().map(|s| s.as_str()).collect()
    }
    
    /// Get platforms by type
    pub fn get_platforms_by_type(&self, platform_type: &str) -> Vec<&Platform> {
        if let Some(names) = self.by_type.get(platform_type) {
            names.iter()
                .filter_map(|name| self.platforms.get(name))
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Get platforms by country
    pub fn get_platforms_by_country(&self, country: &str) -> Vec<&Platform> {
        if let Some(names) = self.by_country.get(country) {
            names.iter()
                .filter_map(|name| self.platforms.get(name))
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Search platforms by criteria
    pub fn search(&self, criteria: &PlatformSearchCriteria) -> Vec<&Platform> {
        let mut results: Vec<&Platform> = self.platforms.values().collect();
        
        // Filter by platform type
        if let Some(ref platform_type) = criteria.platform_type {
            results.retain(|platform| self.get_platform_type(platform) == *platform_type);
        }
        
        // Filter by country
        if let Some(ref country) = criteria.country {
            results.retain(|platform| platform.country() == country);
        }
        
        // Filter by payload capacity
        if let Some(min_payload) = criteria.min_payload_kg {
            results.retain(|platform| platform.max_payload_kg() >= min_payload);
        }
        
        if let Some(max_payload) = criteria.max_payload_kg {
            results.retain(|platform| platform.max_payload_kg() <= max_payload);
        }
        
        // Filter by power availability
        if let Some(min_power) = criteria.min_power_kw {
            results.retain(|platform| platform.available_power_kw() >= min_power);
        }
        
        if let Some(max_power) = criteria.max_power_kw {
            results.retain(|platform| platform.available_power_kw() <= max_power);
        }
        
        // Filter by range
        if let Some(min_range) = criteria.min_range_km {
            results.retain(|platform| platform.max_range_km() >= min_range);
        }
        
        if let Some(max_range) = criteria.max_range_km {
            results.retain(|platform| platform.max_range_km() <= max_range);
        }
        
        results
    }
    
    /// Get all available platform types
    pub fn get_platform_types(&self) -> Vec<&str> {
        self.by_type.keys().map(|s| s.as_str()).collect()
    }
    
    /// Get all available countries
    pub fn get_countries(&self) -> Vec<&str> {
        self.by_country.keys().map(|s| s.as_str()).collect()
    }
    
    /// Get statistics about the database
    pub fn get_statistics(&self) -> PlatformDatabaseStats {
        PlatformDatabaseStats {
            total_platforms: self.platforms.len(),
            platform_types: self.by_type.len(),
            countries: self.by_country.len(),
            platforms_by_type: self.by_type.iter()
                .map(|(k, v)| (k.clone(), v.len()))
                .collect(),
            platforms_by_country: self.by_country.iter()
                .map(|(k, v)| (k.clone(), v.len()))
                .collect(),
        }
    }
    
    /// Remove a platform from the database
    pub fn remove_platform(&mut self, name: &str) -> Option<Platform> {
        if let Some(platform) = self.platforms.remove(name) {
            let platform_type = self.get_platform_type(&platform);
            let country = platform.country().to_string();
            
            // Remove from type index
            if let Some(names) = self.by_type.get_mut(&platform_type) {
                names.retain(|n| n != name);
                if names.is_empty() {
                    self.by_type.remove(&platform_type);
                }
            }
            
            // Remove from country index
            if let Some(names) = self.by_country.get_mut(&country) {
                names.retain(|n| n != name);
                if names.is_empty() {
                    self.by_country.remove(&country);
                }
            }
            
            Some(platform)
        } else {
            None
        }
    }
    
    /// Clear all platforms from the database
    pub fn clear(&mut self) {
        self.platforms.clear();
        self.by_type.clear();
        self.by_country.clear();
    }
    
    /// Get the number of platforms in the database
    pub fn len(&self) -> usize {
        self.platforms.len()
    }
    
    /// Check if the database is empty
    pub fn is_empty(&self) -> bool {
        self.platforms.is_empty()
    }
    
    /// Helper function to get platform type as string
    fn get_platform_type(&self, platform: &Platform) -> String {
        match platform {
            Platform::Aircraft(_) => "Aircraft".to_string(),
            Platform::Ship(_) => "Ship".to_string(),
            Platform::GroundVehicle(_) => "GroundVehicle".to_string(),
            Platform::Drone(_) => "Drone".to_string(),
            Platform::Satellite(_) => "Satellite".to_string(),
            Platform::FixedSite(_) => "FixedSite".to_string(),
            Platform::Personnel(_) => "Personnel".to_string(),
        }
    }
}

/// Statistics about the platform database
#[derive(Debug, Clone)]
pub struct PlatformDatabaseStats {
    /// Total number of platforms
    pub total_platforms: usize,
    
    /// Number of different platform types
    pub platform_types: usize,
    
    /// Number of different countries
    pub countries: usize,
    
    /// Number of platforms by type
    pub platforms_by_type: HashMap<String, usize>,
    
    /// Number of platforms by country
    pub platforms_by_country: HashMap<String, usize>,
}

impl Default for PlatformDatabase {
    fn default() -> Self {
        Self::new()
    }
}
