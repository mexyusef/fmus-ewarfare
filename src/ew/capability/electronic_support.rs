//! Electronic Support (ES) capabilities for electronic warfare systems
//!
//! This module provides types and functionality for modeling electronic support
//! capabilities used to detect, intercept, identify, locate, and analyze
//! sources of electromagnetic energy.

use crate::ew::frequency::{Frequency, FrequencyRange};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Represents electronic support capabilities in an electronic warfare system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ESCapability {
    /// Range at which signals can be detected
    pub detection_range_km: f64,
    
    /// Range at which signals can be accurately identified
    pub identification_range_km: f64,
    
    /// Frequency ranges this ES capability can monitor
    pub monitored_frequency_ranges: Vec<FrequencyRange>,
    
    /// Types of signals this capability can detect and analyze
    pub signal_types: Vec<SignalType>,
    
    /// Direction finding capabilities
    pub direction_finding: Option<DirectionFindingCapability>,
    
    /// Signal parameter measurement capabilities
    pub parameter_measurement: Option<ParameterMeasurementCapability>,
    
    /// Database of known emitters for identification
    pub emitter_database: HashMap<String, EmitterProfile>,
}

impl ESCapability {
    /// Create a new electronic support capability
    pub fn new() -> Self {
        ESCapability {
            detection_range_km: 0.0,
            identification_range_km: 0.0,
            monitored_frequency_ranges: Vec::new(),
            signal_types: Vec::new(),
            direction_finding: None,
            parameter_measurement: None,
            emitter_database: HashMap::new(),
        }
    }
    
    /// Set the detection range of this ES capability
    pub fn with_detection_range(mut self, range_km: f64) -> Self {
        self.detection_range_km = range_km;
        self
    }
    
    /// Set the identification range of this ES capability
    pub fn with_identification_range(mut self, range_km: f64) -> Self {
        self.identification_range_km = range_km;
        self
    }
    
    /// Add a frequency range to monitor
    pub fn with_monitored_frequency_range(mut self, range: FrequencyRange) -> Self {
        self.monitored_frequency_ranges.push(range);
        self
    }
    
    /// Add a signal type to detect
    pub fn with_signal_type(mut self, signal_type: SignalType) -> Self {
        self.signal_types.push(signal_type);
        self
    }
    
    /// Set the direction finding capability
    pub fn with_direction_finding(mut self, capability: DirectionFindingCapability) -> Self {
        self.direction_finding = Some(capability);
        self
    }
    
    /// Set the parameter measurement capability
    pub fn with_parameter_measurement(mut self, capability: ParameterMeasurementCapability) -> Self {
        self.parameter_measurement = Some(capability);
        self
    }
    
    /// Add an emitter profile to the database
    pub fn with_emitter_profile(mut self, name: impl Into<String>, profile: EmitterProfile) -> Self {
        self.emitter_database.insert(name.into(), profile);
        self
    }
    
    /// Check if a frequency is within the monitored ranges
    pub fn can_monitor(&self, frequency: &Frequency) -> bool {
        self.monitored_frequency_ranges.iter().any(|range| range.contains(frequency))
    }
    
    /// Calculate the probability of detecting a signal
    pub fn detection_probability(&self, signal_strength: f64, distance_km: f64, frequency: &Frequency) -> f64 {
        // Basic detection probability model
        if !self.can_monitor(frequency) {
            return 0.0;
        }
        
        if distance_km > self.detection_range_km {
            return 0.0;
        }
        
        // Simple distance-based attenuation model
        let distance_factor = 1.0 - (distance_km / self.detection_range_km).min(1.0);
        
        // Signal strength factor (assuming signal_strength is normalized 0.0-1.0)
        let strength_factor = signal_strength.min(1.0).max(0.0);
        
        // Combine factors
        distance_factor * strength_factor
    }
    
    /// Calculate the probability of correctly identifying a signal
    pub fn identification_probability(&self, signal_type: &SignalType, distance_km: f64, signal_duration_ms: f64) -> f64 {
        // Check if we can detect this signal type
        if !self.signal_types.contains(signal_type) {
            return 0.0;
        }
        
        if distance_km > self.identification_range_km {
            return 0.0;
        }
        
        // Distance factor
        let distance_factor = 1.0 - (distance_km / self.identification_range_km).min(1.0);
        
        // Duration factor (longer signals are easier to identify)
        let duration_factor = (signal_duration_ms / 100.0).min(1.0);
        
        // Combine factors
        distance_factor * duration_factor * 0.9 // Maximum 90% identification probability
    }
}

/// Types of signals that can be detected
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SignalType {
    /// Radar signals
    Radar,
    
    /// Communication signals
    Communications,
    
    /// Navigation signals
    Navigation,
    
    /// Identification Friend or Foe (IFF) signals
    IFF,
    
    /// Command and control signals
    CommandControl,
    
    /// Weapon guidance signals
    WeaponGuidance,
    
    /// Altimeter signals
    Altimeter,
    
    /// Other signal types
    Other(String),
}

/// Direction finding capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectionFindingCapability {
    /// Accuracy of direction finding in degrees
    pub accuracy_degrees: f64,
    
    /// Time required to acquire a bearing in seconds
    pub acquisition_time_seconds: f64,
    
    /// Techniques used for direction finding
    pub techniques: Vec<DirectionFindingTechnique>,
}

/// Direction finding techniques
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DirectionFindingTechnique {
    /// Amplitude comparison
    AmplitudeComparison,
    
    /// Phase comparison
    PhaseComparison,
    
    /// Time difference of arrival
    TimeDifferenceOfArrival,
    
    /// Frequency difference of arrival
    FrequencyDifferenceOfArrival,
    
    /// Rotating directional antenna
    RotatingAntenna,
    
    /// Interferometry
    Interferometry,
}

/// Parameter measurement capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterMeasurementCapability {
    /// Frequency measurement accuracy in MHz
    pub frequency_accuracy_mhz: f64,
    
    /// Pulse width measurement accuracy in nanoseconds
    pub pulse_width_accuracy_ns: f64,
    
    /// Pulse repetition interval accuracy in microseconds
    pub pri_accuracy_us: f64,
    
    /// Scan rate measurement accuracy in Hz
    pub scan_rate_accuracy_hz: f64,
}

/// Profile of an emitter for identification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmitterProfile {
    /// Name of the emitter
    pub name: String,
    
    /// Type of the emitter
    pub emitter_type: EmitterType,
    
    /// Operating frequency ranges
    pub frequency_ranges: Vec<FrequencyRange>,
    
    /// Signal characteristics
    pub signal_characteristics: HashMap<String, String>,
    
    /// Threat level
    pub threat_level: ThreatLevel,
}

/// Types of emitters
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EmitterType {
    /// Search radar
    SearchRadar,
    
    /// Fire control radar
    FireControlRadar,
    
    /// Height finder radar
    HeightFinderRadar,
    
    /// Surface-to-air missile radar
    SAMRadar,
    
    /// Airborne early warning radar
    AEWRadar,
    
    /// Ground-controlled intercept radar
    GCIRadar,
    
    /// Weather radar
    WeatherRadar,
    
    /// Navigation radar
    NavigationRadar,
    
    /// Communications system
    CommunicationsSystem,
    
    /// Other emitter type
    Other(String),
}

/// Threat levels for emitters
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ThreatLevel {
    /// Friendly emitter
    Friendly,
    
    /// Neutral emitter
    Neutral,
    
    /// Potential threat
    Potential,
    
    /// Moderate threat
    Moderate,
    
    /// Severe threat
    Severe,
    
    /// Critical threat
    Critical,
} 