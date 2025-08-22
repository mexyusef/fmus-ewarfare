//! Deception capabilities for electronic warfare systems
//!
//! This module provides types and functionality for modeling deception techniques
//! used to mislead enemy electronic systems and provide false information.

use crate::ew::frequency::{Frequency, FrequencyRange};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Represents a deception capability in an electronic warfare system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeceptionCapability {
    /// Types of deception this capability can perform
    pub deception_types: Vec<DeceptionType>,
    
    /// Effective range of the deception capability in km
    pub effective_range: f64,
    
    /// Frequency ranges covered by this deception capability
    pub frequency_ranges: Vec<FrequencyRange>,
    
    /// Limitations of the deception capability
    pub limitations: Vec<String>,
}

impl DeceptionCapability {
    /// Create a new deception capability
    pub fn new() -> Self {
        DeceptionCapability {
            deception_types: Vec::new(),
            effective_range: 0.0,
            frequency_ranges: Vec::new(),
            limitations: Vec::new(),
        }
    }
    
    /// Add a deception type to this capability
    pub fn with_deception_type(mut self, deception_type: DeceptionType) -> Self {
        self.deception_types.push(deception_type);
        self
    }
    
    /// Set the effective range of this deception capability
    pub fn with_range(mut self, range_km: f64) -> Self {
        self.effective_range = range_km;
        self
    }
    
    /// Add a frequency range to this deception capability
    pub fn with_frequency_range(mut self, range: FrequencyRange) -> Self {
        self.frequency_ranges.push(range);
        self
    }
    
    /// Add a limitation to this deception capability
    pub fn with_limitation(mut self, limitation: impl Into<String>) -> Self {
        self.limitations.push(limitation.into());
        self
    }
    
    /// Check if this capability can perform a specific type of deception
    pub fn can_perform(&self, deception_type: &DeceptionType) -> bool {
        self.deception_types.contains(deception_type)
    }
    
    /// Check if this capability can operate at a specific frequency
    pub fn can_operate_at(&self, frequency: &Frequency) -> bool {
        self.frequency_ranges.iter().any(|range| range.contains(frequency))
    }
    
    /// Calculate the effectiveness of a deception against a target
    pub fn calculate_effectiveness(
        &self,
        target: &impl DeceptionTarget,
        deception_type: &DeceptionType,
        distance_km: f64,
    ) -> f64 {
        // Check if we can perform this type of deception
        if !self.can_perform(deception_type) {
            return 0.0;
        }
        
        // Check if we're within effective range
        if distance_km > self.effective_range {
            return 0.0;
        }
        
        // Calculate base effectiveness based on distance
        let distance_factor = 1.0 - (distance_km / self.effective_range).min(1.0);
        
        // Get target's vulnerability to this deception
        let target_vulnerability = target.vulnerability_to(deception_type);
        
        // Combine factors
        let effectiveness = distance_factor * target_vulnerability * deception_type.base_effectiveness();
        
        // Clamp to 0.0-1.0 range
        effectiveness.min(1.0).max(0.0)
    }
}

/// Trait for targets that can be deceived
pub trait DeceptionTarget {
    /// Return the vulnerability of this target to a specific deception type
    fn vulnerability_to(&self, deception_type: &DeceptionType) -> f64;
}

/// Types of deception used in electronic warfare
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DeceptionType {
    /// False target generation
    FalseTarget,
    
    /// False position indication
    FalsePosition,
    
    /// False heading or track
    FalseHeading,
    
    /// False speed or velocity
    FalseSpeed,
    
    /// False range information
    FalseRange,
    
    /// False system status
    FalseStatus,
    
    /// False identification
    FalseIdentification,
    
    /// False communications
    FalseCommunications,
    
    /// Chaff deployment
    Chaff,
    
    /// Flare deployment
    Flare,
    
    /// Decoy deployment
    Decoy(DecoyType),
}

impl DeceptionType {
    /// Get the base effectiveness for this deception type
    pub fn base_effectiveness(&self) -> f64 {
        match self {
            DeceptionType::FalseTarget => 0.85,
            DeceptionType::FalsePosition => 0.80,
            DeceptionType::FalseHeading => 0.75,
            DeceptionType::FalseSpeed => 0.70,
            DeceptionType::FalseRange => 0.85,
            DeceptionType::FalseStatus => 0.60,
            DeceptionType::FalseIdentification => 0.75,
            DeceptionType::FalseCommunications => 0.65,
            DeceptionType::Chaff => 0.90,
            DeceptionType::Flare => 0.85,
            DeceptionType::Decoy(decoy_type) => match decoy_type {
                DecoyType::Aircraft => 0.80,
                DecoyType::Ship => 0.85,
                DecoyType::Radar => 0.90,
                DecoyType::Communications => 0.75,
                DecoyType::Missile => 0.70,
                DecoyType::Other(_) => 0.65,
            },
        }
    }
}

/// Types of decoys used in electronic warfare
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DecoyType {
    /// Aircraft decoy
    Aircraft,
    
    /// Ship decoy
    Ship,
    
    /// Radar decoy
    Radar,
    
    /// Communications decoy
    Communications,
    
    /// Missile decoy
    Missile,
    
    /// Other decoy type
    Other(String),
} 