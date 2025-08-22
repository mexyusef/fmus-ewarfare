//! Jamming capabilities for electronic warfare systems
//!
//! This module provides types and functionality for modeling jamming techniques
//! used to disrupt enemy communications, radar, and other electronic systems.

use crate::ew::frequency::{Frequency, FrequencyRange};
use crate::ew::power::{PowerOutput, PowerLevel};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Represents a jamming capability in an electronic warfare system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JammingCapability {
    /// Available jamming techniques
    pub jamming_techniques: Vec<JammingTechnique>,
    
    /// Effective range of the jamming capability
    pub effective_range: f64, // in kilometers
    
    /// Available power levels for the jamming capability
    pub power_levels: Vec<PowerLevel>,
    
    /// Frequency ranges that can be jammed
    pub frequency_ranges: Vec<FrequencyRange>,
}

impl JammingCapability {
    /// Create a new jamming capability
    pub fn new() -> Self {
        JammingCapability {
            jamming_techniques: Vec::new(),
            effective_range: 0.0,
            power_levels: Vec::new(),
            frequency_ranges: Vec::new(),
        }
    }
    
    /// Add a jamming technique to this capability
    pub fn with_technique(mut self, technique: JammingTechnique) -> Self {
        self.jamming_techniques.push(technique);
        self
    }
    
    /// Set the effective range of this jamming capability
    pub fn with_range(mut self, range_km: f64) -> Self {
        self.effective_range = range_km;
        self
    }
    
    /// Add a power level to this jamming capability
    pub fn with_power(mut self, power: PowerLevel) -> Self {
        self.power_levels.push(power);
        self
    }
    
    /// Add a frequency range to this jamming capability
    pub fn with_frequency_range(mut self, range: FrequencyRange) -> Self {
        self.frequency_ranges.push(range);
        self
    }
    
    /// Calculate the effectiveness of jamming against a target
    pub fn calculate_effectiveness(&self, target: &impl JammingTarget, technique: &JammingTechnique, power_allocation: f64) -> f64 {
        // Simple model: effectiveness is based on power, technique effectiveness against target, and range
        let base_effectiveness = match technique {
            JammingTechnique::NoiseJamming(noise_type) => noise_type.effectiveness_factor(),
            JammingTechnique::DeceptiveJamming(deception_type) => deception_type.effectiveness_factor(),
            JammingTechnique::BarrageJamming => 0.7,
            JammingTechnique::SpotJamming => 0.9,
            JammingTechnique::SweepJamming => 0.6,
            JammingTechnique::RepeatJamming => 0.75,
            JammingTechnique::VelocityGateStealingJamming => 0.85,
            JammingTechnique::RangeGateStealingJamming => 0.8,
        };
        
        // Factor in power allocation (0.0 to 1.0)
        let power_factor = power_allocation.min(1.0).max(0.0);
        
        // Target's vulnerability to this technique
        let target_vulnerability = target.vulnerability_to(technique);
        
        // Final effectiveness calculation
        base_effectiveness * power_factor * target_vulnerability
    }
}

/// Trait for targets that can be jammed
pub trait JammingTarget {
    /// Return the vulnerability of this target to a specific jamming technique
    fn vulnerability_to(&self, technique: &JammingTechnique) -> f64;
}

/// Different jamming techniques used in electronic warfare
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JammingTechnique {
    /// Noise jamming uses broadband noise to overwhelm target receivers
    NoiseJamming(NoiseJammingTechnique),
    
    /// Deceptive jamming creates false signals to confuse target systems
    DeceptiveJamming(DeceptiveJammingTechnique),
    
    /// Barrage jamming spreads power across a wide frequency band
    BarrageJamming,
    
    /// Spot jamming concentrates power on a specific frequency
    SpotJamming,
    
    /// Sweep jamming moves through a range of frequencies
    SweepJamming,
    
    /// Repeat jamming records and retransmits enemy signals
    RepeatJamming,
    
    /// Velocity gate stealing manipulates target Doppler processing
    VelocityGateStealingJamming,
    
    /// Range gate stealing manipulates target range gates
    RangeGateStealingJamming,
}

/// Types of noise jamming techniques
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NoiseJammingTechnique {
    /// Broadband noise jamming
    Broadband,
    
    /// Narrowband noise jamming
    Narrowband,
    
    /// Bandpass noise jamming
    Bandpass,
    
    /// Pulsed noise jamming
    Pulsed,
}

impl NoiseJammingTechnique {
    /// Get the base effectiveness factor for this noise jamming technique
    pub fn effectiveness_factor(&self) -> f64 {
        match self {
            NoiseJammingTechnique::Broadband => 0.65,
            NoiseJammingTechnique::Narrowband => 0.85,
            NoiseJammingTechnique::Bandpass => 0.75,
            NoiseJammingTechnique::Pulsed => 0.80,
        }
    }
}

/// Types of deceptive jamming techniques
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DeceptiveJammingTechnique {
    /// False target generation
    FalseTarget,
    
    /// Range deception
    RangeDeception,
    
    /// Angle deception
    AngleDeception,
    
    /// Velocity deception
    VelocityDeception,
}

impl DeceptiveJammingTechnique {
    /// Get the base effectiveness factor for this deceptive jamming technique
    pub fn effectiveness_factor(&self) -> f64 {
        match self {
            DeceptiveJammingTechnique::FalseTarget => 0.80,
            DeceptiveJammingTechnique::RangeDeception => 0.75,
            DeceptiveJammingTechnique::AngleDeception => 0.70,
            DeceptiveJammingTechnique::VelocityDeception => 0.85,
        }
    }
} 