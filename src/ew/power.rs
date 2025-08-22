//! Power module for electronic warfare systems
//!
//! This module provides types and functionality for modeling power output
//! and power levels of electronic warfare systems.

use serde::{Serialize, Deserialize};
use std::fmt;

/// Represents power output in an electronic warfare system
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct PowerOutput {
    /// Power value in watts
    value: f64,
}

impl PowerOutput {
    /// Create a new power output with the given value in watts
    pub fn new(value_watts: f64) -> Self {
        PowerOutput { value: value_watts }
    }
    
    /// Create a new power output with the given value in kilowatts
    pub fn from_kilowatts(value_kw: f64) -> Self {
        PowerOutput { value: value_kw * 1_000.0 }
    }
    
    /// Create a new power output with the given value in milliwatts
    pub fn from_milliwatts(value_mw: f64) -> Self {
        PowerOutput { value: value_mw / 1_000.0 }
    }
    
    /// Get the power output in watts
    pub fn watts(&self) -> f64 {
        self.value
    }
    
    /// Get the power output in kilowatts
    pub fn kilowatts(&self) -> f64 {
        self.value / 1_000.0
    }
    
    /// Get the power output in milliwatts
    pub fn milliwatts(&self) -> f64 {
        self.value * 1_000.0
    }
    
    /// Get a descriptive category for this power level
    pub fn category(&self) -> PowerCategory {
        match self.value {
            v if v < 1.0 => PowerCategory::VeryLow,
            v if v < 100.0 => PowerCategory::Low,
            v if v < 1_000.0 => PowerCategory::Medium,
            v if v < 10_000.0 => PowerCategory::High,
            _ => PowerCategory::VeryHigh,
        }
    }
    
    /// Calculate dBW (decibels relative to 1 watt)
    pub fn dbw(&self) -> f64 {
        10.0 * (self.value as f64).log10()
    }
    
    /// Calculate dBm (decibels relative to 1 milliwatt)
    pub fn dbm(&self) -> f64 {
        10.0 * (self.value * 1000.0).log10()
    }
}

impl fmt::Display for PowerOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.value >= 1_000.0 {
            write!(f, "{:.2} kW", self.kilowatts())
        } else if self.value < 1.0 {
            write!(f, "{:.2} mW", self.milliwatts())
        } else {
            write!(f, "{:.2} W", self.watts())
        }
    }
}

/// Categories of power output
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerCategory {
    /// Very low power (< 1W)
    VeryLow,
    
    /// Low power (1-100W)
    Low,
    
    /// Medium power (100-1,000W)
    Medium,
    
    /// High power (1-10kW)
    High,
    
    /// Very high power (>10kW)
    VeryHigh,
}

impl fmt::Display for PowerCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", match self {
            PowerCategory::VeryLow => "Very Low Power",
            PowerCategory::Low => "Low Power",
            PowerCategory::Medium => "Medium Power",
            PowerCategory::High => "High Power",
            PowerCategory::VeryHigh => "Very High Power",
        })
    }
}

/// Represents a power level setting in an electronic warfare system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PowerLevel {
    /// The power output at this level
    pub output: PowerOutput,
    
    /// Name/description of this power level
    pub name: String,
    
    /// Typical range in kilometers at this power level
    pub typical_range_km: f64,
    
    /// Power consumption in watts at this level
    pub power_consumption: f64,
}

impl PowerLevel {
    /// Create a new power level
    pub fn new(output: PowerOutput, name: impl Into<String>, range_km: f64, consumption: f64) -> Self {
        PowerLevel {
            output,
            name: name.into(),
            typical_range_km: range_km,
            power_consumption: consumption,
        }
    }
    
    /// Get the efficiency ratio (output power / consumed power)
    pub fn efficiency(&self) -> f64 {
        self.output.watts() / self.power_consumption
    }
    
    /// Create a standard set of power levels for an EW system
    pub fn standard_levels(max_power: PowerOutput) -> Vec<PowerLevel> {
        let max_watts = max_power.watts();
        let max_range = 10.0 * max_power.kilowatts().sqrt(); // Simple model for range
        
        vec![
            PowerLevel::new(
                PowerOutput::new(max_watts * 0.1),
                "Low",
                max_range * 0.3,
                max_watts * 0.15,
            ),
            PowerLevel::new(
                PowerOutput::new(max_watts * 0.5),
                "Medium",
                max_range * 0.7,
                max_watts * 0.6,
            ),
            PowerLevel::new(
                max_power,
                "High",
                max_range,
                max_watts * 1.2,
            ),
        ]
    }
}

impl fmt::Display for PowerLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {} (Range: {:.1} km)", self.name, self.output, self.typical_range_km)
    }
} 