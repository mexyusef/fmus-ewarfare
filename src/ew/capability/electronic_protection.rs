//! Electronic Protection (EP) capabilities for electronic warfare systems
//!
//! This module provides types and functionality for modeling electronic protection
//! capabilities used to defend against electronic attacks.

use serde::{Serialize, Deserialize};

/// Represents electronic protection capabilities in an electronic warfare system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EPCapability {
    /// Protection techniques available
    pub protection_techniques: Vec<ProtectionTechnique>,
    
    /// Effectiveness of the protection (0.0 to 1.0)
    pub effectiveness: f64,
}

impl EPCapability {
    /// Create a new electronic protection capability
    pub fn new() -> Self {
        EPCapability {
            protection_techniques: Vec::new(),
            effectiveness: 0.0,
        }
    }
    
    /// Set the effectiveness of this protection
    pub fn with_effectiveness(mut self, effectiveness: f64) -> Self {
        self.effectiveness = effectiveness.min(1.0).max(0.0);
        self
    }
    
    /// Add a protection technique
    pub fn with_technique(mut self, technique: ProtectionTechnique) -> Self {
        self.protection_techniques.push(technique);
        self
    }
}

/// Electronic protection techniques
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProtectionTechnique {
    /// Frequency hopping to avoid jamming
    FrequencyHopping,
    
    /// Spread spectrum techniques
    SpreadSpectrum,
    
    /// Antenna side lobe reduction
    SideLobeReduction,
    
    /// Burst transmission
    BurstTransmission,
    
    /// Variable pulse repetition frequency
    VariablePRF,
    
    /// Polarization diversity
    PolarizationDiversity,
    
    /// ECCM (Electronic Counter-Countermeasures)
    ECCM,
} 