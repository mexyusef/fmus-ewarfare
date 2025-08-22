//! Anti-Radiation capabilities for electronic warfare systems
//!
//! This module provides types and functionality for modeling anti-radiation
//! capabilities used to target and suppress enemy emitters.

use crate::ew::frequency::{Frequency, FrequencyRange};
use serde::{Serialize, Deserialize};

/// Represents anti-radiation capabilities in an electronic warfare system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AntiRadiationCapability {
    /// Frequency ranges that can be targeted
    pub targetable_frequency_ranges: Vec<FrequencyRange>,
    
    /// Maximum targeting range in km
    pub max_targeting_range_km: f64,
    
    /// Time to acquire a target in seconds
    pub acquisition_time_seconds: f64,
    
    /// Targeting accuracy in meters
    pub targeting_accuracy_meters: f64,
}

impl AntiRadiationCapability {
    /// Create a new anti-radiation capability
    pub fn new() -> Self {
        AntiRadiationCapability {
            targetable_frequency_ranges: Vec::new(),
            max_targeting_range_km: 0.0,
            acquisition_time_seconds: 0.0,
            targeting_accuracy_meters: 0.0,
        }
    }
    
    /// Set the maximum targeting range
    pub fn with_max_range(mut self, range_km: f64) -> Self {
        self.max_targeting_range_km = range_km;
        self
    }
    
    /// Set the acquisition time
    pub fn with_acquisition_time(mut self, time_seconds: f64) -> Self {
        self.acquisition_time_seconds = time_seconds;
        self
    }
    
    /// Set the targeting accuracy
    pub fn with_targeting_accuracy(mut self, accuracy_meters: f64) -> Self {
        self.targeting_accuracy_meters = accuracy_meters;
        self
    }
    
    /// Add a targetable frequency range
    pub fn with_frequency_range(mut self, range: FrequencyRange) -> Self {
        self.targetable_frequency_ranges.push(range);
        self
    }
    
    /// Check if a frequency is targetable
    pub fn can_target(&self, frequency: &Frequency) -> bool {
        self.targetable_frequency_ranges.iter().any(|range| range.contains(frequency))
    }
} 