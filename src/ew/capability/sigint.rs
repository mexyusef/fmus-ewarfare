//! Signal Intelligence (SIGINT) capabilities for electronic warfare systems
//!
//! This module provides types and functionality for modeling signal intelligence
//! capabilities used to collect and analyze electromagnetic emissions.

use crate::ew::frequency::{Frequency, FrequencyRange};
use serde::{Serialize, Deserialize};

/// Represents signal intelligence capabilities in an electronic warfare system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SIGINTCapability {
    /// Types of SIGINT this capability can perform
    pub sigint_types: Vec<SIGINTType>,
    
    /// Frequency ranges that can be monitored
    pub monitored_frequency_ranges: Vec<FrequencyRange>,
    
    /// Maximum collection range in km
    pub max_collection_range_km: f64,
    
    /// Sensitivity in dBm
    pub sensitivity_dbm: f64,
}

impl SIGINTCapability {
    /// Create a new SIGINT capability
    pub fn new() -> Self {
        SIGINTCapability {
            sigint_types: Vec::new(),
            monitored_frequency_ranges: Vec::new(),
            max_collection_range_km: 0.0,
            sensitivity_dbm: 0.0,
        }
    }
    
    /// Add a SIGINT type
    pub fn with_sigint_type(mut self, sigint_type: SIGINTType) -> Self {
        self.sigint_types.push(sigint_type);
        self
    }
    
    /// Add a frequency range to monitor
    pub fn with_frequency_range(mut self, range: FrequencyRange) -> Self {
        self.monitored_frequency_ranges.push(range);
        self
    }
    
    /// Set the maximum collection range
    pub fn with_max_range(mut self, range_km: f64) -> Self {
        self.max_collection_range_km = range_km;
        self
    }
    
    /// Set the sensitivity
    pub fn with_sensitivity(mut self, sensitivity_dbm: f64) -> Self {
        self.sensitivity_dbm = sensitivity_dbm;
        self
    }
    
    /// Check if a frequency can be monitored
    pub fn can_monitor(&self, frequency: &Frequency) -> bool {
        self.monitored_frequency_ranges.iter().any(|range| range.contains(frequency))
    }
}

/// Types of signal intelligence
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SIGINTType {
    /// Communications Intelligence (COMINT)
    COMINT,
    
    /// Electronic Intelligence (ELINT)
    ELINT,
    
    /// Foreign Instrumentation Signals Intelligence (FISINT)
    FISINT,
    
    /// Radar Intelligence (RADINT)
    RADINT,
    
    /// Telemetry Intelligence (TELINT)
    TELINT,
} 