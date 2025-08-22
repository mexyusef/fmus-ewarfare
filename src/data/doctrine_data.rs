//! Doctrine database implementation
//!
//! This module provides a database for storing and querying doctrine data.

use std::collections::HashMap;
use crate::doctrine::Doctrine;

/// Database for storing doctrine data
#[derive(Debug, Clone)]
pub struct DoctrineDatabase {
    /// Doctrines indexed by name
    doctrines: HashMap<String, Doctrine>,
    
    /// Doctrines indexed by type
    by_type: HashMap<String, Vec<String>>,
    
    /// Doctrines indexed by country/organization
    by_organization: HashMap<String, Vec<String>>,
    
    /// Doctrines indexed by domain
    by_domain: HashMap<String, Vec<String>>,
}

impl DoctrineDatabase {
    /// Create a new doctrine database
    pub fn new() -> Self {
        DoctrineDatabase {
            doctrines: HashMap::new(),
            by_type: HashMap::new(),
            by_organization: HashMap::new(),
            by_domain: HashMap::new(),
        }
    }
    
    /// Add a doctrine to the database
    pub fn add_doctrine(&mut self, doctrine: Doctrine) {
        let name = doctrine.name.clone();
        let doctrine_type = doctrine.doctrine_type.clone();
        let organization = doctrine.organization.clone();
        let domain = doctrine.domain.clone();
        
        // Add to type index
        self.by_type.entry(doctrine_type).or_insert_with(Vec::new).push(name.clone());
        
        // Add to organization index
        self.by_organization.entry(organization).or_insert_with(Vec::new).push(name.clone());
        
        // Add to domain index
        self.by_domain.entry(domain).or_insert_with(Vec::new).push(name.clone());
        
        // Add to main storage
        self.doctrines.insert(name, doctrine);
    }
    
    /// Get a doctrine by name
    pub fn get_doctrine(&self, name: &str) -> Option<&Doctrine> {
        self.doctrines.get(name)
    }
    
    /// List all doctrine names
    pub fn list_doctrines(&self) -> Vec<&str> {
        self.doctrines.keys().map(|s| s.as_str()).collect()
    }
    
    /// Get doctrines by type
    pub fn get_doctrines_by_type(&self, doctrine_type: &str) -> Vec<&Doctrine> {
        if let Some(names) = self.by_type.get(doctrine_type) {
            names.iter()
                .filter_map(|name| self.doctrines.get(name))
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Get doctrines by organization
    pub fn get_doctrines_by_organization(&self, organization: &str) -> Vec<&Doctrine> {
        if let Some(names) = self.by_organization.get(organization) {
            names.iter()
                .filter_map(|name| self.doctrines.get(name))
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Get doctrines by domain
    pub fn get_doctrines_by_domain(&self, domain: &str) -> Vec<&Doctrine> {
        if let Some(names) = self.by_domain.get(domain) {
            names.iter()
                .filter_map(|name| self.doctrines.get(name))
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Search doctrines by multiple criteria
    pub fn search(&self, criteria: &DoctrineSearchCriteria) -> Vec<&Doctrine> {
        let mut results: Vec<&Doctrine> = self.doctrines.values().collect();
        
        // Filter by doctrine type
        if let Some(ref doctrine_type) = criteria.doctrine_type {
            results.retain(|doctrine| doctrine.doctrine_type == *doctrine_type);
        }
        
        // Filter by organization
        if let Some(ref organization) = criteria.organization {
            results.retain(|doctrine| doctrine.organization == *organization);
        }
        
        // Filter by domain
        if let Some(ref domain) = criteria.domain {
            results.retain(|doctrine| doctrine.domain == *domain);
        }
        
        // Filter by effectiveness threshold
        if let Some(min_effectiveness) = criteria.min_effectiveness {
            results.retain(|doctrine| doctrine.effectiveness >= min_effectiveness);
        }
        
        // Filter by applicability
        if let Some(ref scenario_type) = criteria.applicable_scenario {
            results.retain(|doctrine| {
                doctrine.applicable_scenarios.contains(scenario_type)
            });
        }
        
        results
    }
    
    /// Get all available doctrine types
    pub fn get_doctrine_types(&self) -> Vec<&str> {
        self.by_type.keys().map(|s| s.as_str()).collect()
    }
    
    /// Get all available organizations
    pub fn get_organizations(&self) -> Vec<&str> {
        self.by_organization.keys().map(|s| s.as_str()).collect()
    }
    
    /// Get all available domains
    pub fn get_domains(&self) -> Vec<&str> {
        self.by_domain.keys().map(|s| s.as_str()).collect()
    }
    
    /// Get statistics about the database
    pub fn get_statistics(&self) -> DoctrineDatabaseStats {
        DoctrineDatabaseStats {
            total_doctrines: self.doctrines.len(),
            doctrine_types: self.by_type.len(),
            organizations: self.by_organization.len(),
            domains: self.by_domain.len(),
            doctrines_by_type: self.by_type.iter()
                .map(|(k, v)| (k.clone(), v.len()))
                .collect(),
            doctrines_by_organization: self.by_organization.iter()
                .map(|(k, v)| (k.clone(), v.len()))
                .collect(),
            doctrines_by_domain: self.by_domain.iter()
                .map(|(k, v)| (k.clone(), v.len()))
                .collect(),
        }
    }
    
    /// Remove a doctrine from the database
    pub fn remove_doctrine(&mut self, name: &str) -> Option<Doctrine> {
        if let Some(doctrine) = self.doctrines.remove(name) {
            let doctrine_type = doctrine.doctrine_type.clone();
            let organization = doctrine.organization.clone();
            let domain = doctrine.domain.clone();
            
            // Remove from type index
            if let Some(names) = self.by_type.get_mut(&doctrine_type) {
                names.retain(|n| n != name);
                if names.is_empty() {
                    self.by_type.remove(&doctrine_type);
                }
            }
            
            // Remove from organization index
            if let Some(names) = self.by_organization.get_mut(&organization) {
                names.retain(|n| n != name);
                if names.is_empty() {
                    self.by_organization.remove(&organization);
                }
            }
            
            // Remove from domain index
            if let Some(names) = self.by_domain.get_mut(&domain) {
                names.retain(|n| n != name);
                if names.is_empty() {
                    self.by_domain.remove(&domain);
                }
            }
            
            Some(doctrine)
        } else {
            None
        }
    }
    
    /// Clear all doctrines from the database
    pub fn clear(&mut self) {
        self.doctrines.clear();
        self.by_type.clear();
        self.by_organization.clear();
        self.by_domain.clear();
    }
    
    /// Get the number of doctrines in the database
    pub fn len(&self) -> usize {
        self.doctrines.len()
    }
    
    /// Check if the database is empty
    pub fn is_empty(&self) -> bool {
        self.doctrines.is_empty()
    }
}

/// Search criteria for doctrines
#[derive(Debug, Clone, Default)]
pub struct DoctrineSearchCriteria {
    /// Doctrine type filter
    pub doctrine_type: Option<String>,
    
    /// Organization filter
    pub organization: Option<String>,
    
    /// Domain filter
    pub domain: Option<String>,
    
    /// Minimum effectiveness threshold
    pub min_effectiveness: Option<f64>,
    
    /// Applicable scenario type
    pub applicable_scenario: Option<String>,
}

/// Statistics about the doctrine database
#[derive(Debug, Clone)]
pub struct DoctrineDatabaseStats {
    /// Total number of doctrines
    pub total_doctrines: usize,
    
    /// Number of different doctrine types
    pub doctrine_types: usize,
    
    /// Number of different organizations
    pub organizations: usize,
    
    /// Number of different domains
    pub domains: usize,
    
    /// Number of doctrines by type
    pub doctrines_by_type: HashMap<String, usize>,
    
    /// Number of doctrines by organization
    pub doctrines_by_organization: HashMap<String, usize>,
    
    /// Number of doctrines by domain
    pub doctrines_by_domain: HashMap<String, usize>,
}

impl Default for DoctrineDatabase {
    fn default() -> Self {
        Self::new()
    }
}
