//! EW system database implementation
//!
//! This module provides a database for storing and querying EW system data.

use std::collections::HashMap;
use crate::ew::system::EWSystem;
use super::EWSystemSearchCriteria;

/// Database for storing EW system data
#[derive(Debug, Clone)]
pub struct EWSystemDatabase {
    /// EW systems indexed by name
    systems: HashMap<String, EWSystem>,
    
    /// Systems indexed by type
    by_type: HashMap<String, Vec<String>>,
    
    /// Systems indexed by capability
    by_capability: HashMap<String, Vec<String>>,
    
    /// Systems indexed by platform compatibility
    by_platform: HashMap<String, Vec<String>>,
}

impl EWSystemDatabase {
    /// Create a new EW system database
    pub fn new() -> Self {
        EWSystemDatabase {
            systems: HashMap::new(),
            by_type: HashMap::new(),
            by_capability: HashMap::new(),
            by_platform: HashMap::new(),
        }
    }
    
    /// Add an EW system to the database
    pub fn add_system(&mut self, system: EWSystem) {
        let name = system.name.clone();
        let system_type = system.system_type.clone();
        
        // Add to type index
        self.by_type.entry(system_type).or_insert_with(Vec::new).push(name.clone());
        
        // Add to capability index
        for capability in &system.capabilities {
            let capability_type = self.get_capability_type(capability);
            self.by_capability.entry(capability_type).or_insert_with(Vec::new).push(name.clone());
        }
        
        // Add to platform compatibility index
        for platform in &system.compatible_platforms {
            self.by_platform.entry(platform.clone()).or_insert_with(Vec::new).push(name.clone());
        }
        
        // Add to main storage
        self.systems.insert(name, system);
    }
    
    /// Get an EW system by name
    pub fn get_system(&self, name: &str) -> Option<&EWSystem> {
        self.systems.get(name)
    }
    
    /// List all EW system names
    pub fn list_systems(&self) -> Vec<&str> {
        self.systems.keys().map(|s| s.as_str()).collect()
    }
    
    /// Get systems by type
    pub fn get_systems_by_type(&self, system_type: &str) -> Vec<&EWSystem> {
        if let Some(names) = self.by_type.get(system_type) {
            names.iter()
                .filter_map(|name| self.systems.get(name))
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Get systems by capability
    pub fn get_systems_by_capability(&self, capability_type: &str) -> Vec<&EWSystem> {
        if let Some(names) = self.by_capability.get(capability_type) {
            names.iter()
                .filter_map(|name| self.systems.get(name))
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Get systems compatible with a platform
    pub fn get_systems_for_platform(&self, platform: &str) -> Vec<&EWSystem> {
        if let Some(names) = self.by_platform.get(platform) {
            names.iter()
                .filter_map(|name| self.systems.get(name))
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Search EW systems by criteria
    pub fn search(&self, criteria: &EWSystemSearchCriteria) -> Vec<&EWSystem> {
        let mut results: Vec<&EWSystem> = self.systems.values().collect();
        
        // Filter by system type
        if let Some(ref system_type) = criteria.system_type {
            results.retain(|system| system.system_type == *system_type);
        }
        
        // Filter by capability type
        if let Some(ref capability_type) = criteria.capability_type {
            results.retain(|system| {
                system.capabilities.iter().any(|cap| self.get_capability_type(cap) == *capability_type)
            });
        }
        
        // Filter by frequency range
        if let Some(min_freq) = criteria.min_frequency_hz {
            results.retain(|system| {
                system.frequency_ranges.iter().any(|range| range.min_frequency.hz() >= min_freq)
            });
        }
        
        if let Some(max_freq) = criteria.max_frequency_hz {
            results.retain(|system| {
                system.frequency_ranges.iter().any(|range| range.max_frequency.hz() <= max_freq)
            });
        }
        
        // Filter by power output
        if let Some(min_power) = criteria.min_power_watts {
            results.retain(|system| {
                system.power_outputs.iter().any(|power| power.watts() >= min_power)
            });
        }
        
        if let Some(max_power) = criteria.max_power_watts {
            results.retain(|system| {
                system.power_outputs.iter().any(|power| power.watts() <= max_power)
            });
        }
        
        // Filter by platform compatibility
        if let Some(ref platform) = criteria.compatible_platform {
            results.retain(|system| system.compatible_platforms.contains(platform));
        }
        
        results
    }
    
    /// Get all available system types
    pub fn get_system_types(&self) -> Vec<&str> {
        self.by_type.keys().map(|s| s.as_str()).collect()
    }
    
    /// Get all available capability types
    pub fn get_capability_types(&self) -> Vec<&str> {
        self.by_capability.keys().map(|s| s.as_str()).collect()
    }
    
    /// Get all compatible platforms
    pub fn get_compatible_platforms(&self) -> Vec<&str> {
        self.by_platform.keys().map(|s| s.as_str()).collect()
    }
    
    /// Get statistics about the database
    pub fn get_statistics(&self) -> EWSystemDatabaseStats {
        EWSystemDatabaseStats {
            total_systems: self.systems.len(),
            system_types: self.by_type.len(),
            capability_types: self.by_capability.len(),
            compatible_platforms: self.by_platform.len(),
            systems_by_type: self.by_type.iter()
                .map(|(k, v)| (k.clone(), v.len()))
                .collect(),
            systems_by_capability: self.by_capability.iter()
                .map(|(k, v)| (k.clone(), v.len()))
                .collect(),
        }
    }
    
    /// Remove an EW system from the database
    pub fn remove_system(&mut self, name: &str) -> Option<EWSystem> {
        if let Some(system) = self.systems.remove(name) {
            let system_type = system.system_type.clone();
            
            // Remove from type index
            if let Some(names) = self.by_type.get_mut(&system_type) {
                names.retain(|n| n != name);
                if names.is_empty() {
                    self.by_type.remove(&system_type);
                }
            }
            
            // Remove from capability index
            for capability in &system.capabilities {
                let capability_type = self.get_capability_type(capability);
                if let Some(names) = self.by_capability.get_mut(&capability_type) {
                    names.retain(|n| n != name);
                    if names.is_empty() {
                        self.by_capability.remove(&capability_type);
                    }
                }
            }
            
            // Remove from platform index
            for platform in &system.compatible_platforms {
                if let Some(names) = self.by_platform.get_mut(platform) {
                    names.retain(|n| n != name);
                    if names.is_empty() {
                        self.by_platform.remove(platform);
                    }
                }
            }
            
            Some(system)
        } else {
            None
        }
    }
    
    /// Clear all systems from the database
    pub fn clear(&mut self) {
        self.systems.clear();
        self.by_type.clear();
        self.by_capability.clear();
        self.by_platform.clear();
    }
    
    /// Get the number of systems in the database
    pub fn len(&self) -> usize {
        self.systems.len()
    }
    
    /// Check if the database is empty
    pub fn is_empty(&self) -> bool {
        self.systems.is_empty()
    }
    
    /// Helper function to get capability type as string
    fn get_capability_type(&self, capability: &crate::ew::capability::EWCapability) -> String {
        match capability {
            crate::ew::capability::EWCapability::Jamming(_) => "Jamming".to_string(),
            crate::ew::capability::EWCapability::Deception(_) => "Deception".to_string(),
            crate::ew::capability::EWCapability::AntiRadiation(_) => "AntiRadiation".to_string(),
            crate::ew::capability::EWCapability::SignalIntelligence(_) => "SignalIntelligence".to_string(),
            crate::ew::capability::EWCapability::ElectronicSupport(_) => "ElectronicSupport".to_string(),
            crate::ew::capability::EWCapability::ElectronicProtection(_) => "ElectronicProtection".to_string(),
        }
    }
}

/// Statistics about the EW system database
#[derive(Debug, Clone)]
pub struct EWSystemDatabaseStats {
    /// Total number of systems
    pub total_systems: usize,
    
    /// Number of different system types
    pub system_types: usize,
    
    /// Number of different capability types
    pub capability_types: usize,
    
    /// Number of compatible platforms
    pub compatible_platforms: usize,
    
    /// Number of systems by type
    pub systems_by_type: HashMap<String, usize>,
    
    /// Number of systems by capability
    pub systems_by_capability: HashMap<String, usize>,
}

impl Default for EWSystemDatabase {
    fn default() -> Self {
        Self::new()
    }
}
