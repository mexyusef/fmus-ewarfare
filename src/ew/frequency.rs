//! Frequency module for electronic warfare systems
//!
//! This module provides types and functionality for modeling radio frequency
//! aspects of electronic warfare systems.

use serde::{Serialize, Deserialize};
use std::fmt;

/// Represents a frequency in the electromagnetic spectrum
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Frequency {
    /// Frequency value in MHz
    value: f64,
}

impl Frequency {
    /// Create a new frequency with the given value in MHz
    pub fn new(value_mhz: f64) -> Self {
        Frequency { value: value_mhz }
    }
    
    /// Create a new frequency with the given value in Hz
    pub fn from_hz(value_hz: f64) -> Self {
        Frequency { value: value_hz / 1_000_000.0 }
    }
    
    /// Create a new frequency with the given value in GHz
    pub fn from_ghz(value_ghz: f64) -> Self {
        Frequency { value: value_ghz * 1_000.0 }
    }
    
    /// Get the frequency value in MHz
    pub fn mhz(&self) -> f64 {
        self.value
    }
    
    /// Get the frequency value in Hz
    pub fn hz(&self) -> f64 {
        self.value * 1_000_000.0
    }
    
    /// Get the frequency value in GHz
    pub fn ghz(&self) -> f64 {
        self.value / 1_000.0
    }
    
    /// Determine the frequency band of this frequency
    pub fn band(&self) -> FrequencyBand {
        match self.value {
            v if v < 30.0 => FrequencyBand::HF,
            v if v < 300.0 => FrequencyBand::VHF,
            v if v < 3_000.0 => FrequencyBand::UHF,
            v if v < 30_000.0 => FrequencyBand::SHF,
            _ => FrequencyBand::EHF,
        }
    }
}

impl fmt::Display for Frequency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.value >= 1_000.0 {
            write!(f, "{:.2} GHz", self.ghz())
        } else {
            write!(f, "{:.2} MHz", self.mhz())
        }
    }
}

/// Radio frequency bands used in electronic warfare
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrequencyBand {
    /// High Frequency (3-30 MHz)
    HF,
    
    /// Very High Frequency (30-300 MHz)
    VHF,
    
    /// Ultra High Frequency (300-3000 MHz)
    UHF,
    
    /// Super High Frequency (3-30 GHz)
    SHF,
    
    /// Extremely High Frequency (30-300 GHz)
    EHF,
}

impl FrequencyBand {
    /// Get the lower frequency bound of this band in MHz
    pub fn lower_bound_mhz(&self) -> f64 {
        match self {
            FrequencyBand::HF => 3.0,
            FrequencyBand::VHF => 30.0,
            FrequencyBand::UHF => 300.0,
            FrequencyBand::SHF => 3_000.0,
            FrequencyBand::EHF => 30_000.0,
        }
    }
    
    /// Get the upper frequency bound of this band in MHz
    pub fn upper_bound_mhz(&self) -> f64 {
        match self {
            FrequencyBand::HF => 30.0,
            FrequencyBand::VHF => 300.0,
            FrequencyBand::UHF => 3_000.0,
            FrequencyBand::SHF => 30_000.0,
            FrequencyBand::EHF => 300_000.0,
        }
    }
    
    /// Get a human-readable description of this frequency band
    pub fn description(&self) -> &'static str {
        match self {
            FrequencyBand::HF => "High Frequency (3-30 MHz)",
            FrequencyBand::VHF => "Very High Frequency (30-300 MHz)",
            FrequencyBand::UHF => "Ultra High Frequency (300-3000 MHz)",
            FrequencyBand::SHF => "Super High Frequency (3-30 GHz)",
            FrequencyBand::EHF => "Extremely High Frequency (30-300 GHz)",
        }
    }
}

impl fmt::Display for FrequencyBand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", match self {
            FrequencyBand::HF => "HF",
            FrequencyBand::VHF => "VHF",
            FrequencyBand::UHF => "UHF",
            FrequencyBand::SHF => "SHF",
            FrequencyBand::EHF => "EHF",
        })
    }
}

/// Represents a range of frequencies
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrequencyRange {
    /// Minimum frequency in the range
    pub min_frequency: Frequency,
    
    /// Maximum frequency in the range
    pub max_frequency: Frequency,
    
    /// The frequency band of this range (determined by the midpoint)
    pub band: FrequencyBand,
}

impl FrequencyRange {
    /// Create a new frequency range with the given min and max frequencies
    pub fn new(min: Frequency, max: Frequency) -> Self {
        let midpoint = Frequency::new((min.mhz() + max.mhz()) / 2.0);
        FrequencyRange {
            min_frequency: min,
            max_frequency: max,
            band: midpoint.band(),
        }
    }
    
    /// Create a frequency range covering an entire frequency band
    pub fn from_band(band: FrequencyBand) -> Self {
        let min = Frequency::new(band.lower_bound_mhz());
        let max = Frequency::new(band.upper_bound_mhz());
        FrequencyRange {
            min_frequency: min,
            max_frequency: max,
            band,
        }
    }
    
    /// Check if this frequency range contains the given frequency
    pub fn contains(&self, frequency: &Frequency) -> bool {
        frequency.mhz() >= self.min_frequency.mhz() && frequency.mhz() <= self.max_frequency.mhz()
    }
    
    /// Get the width of this frequency range in MHz
    pub fn bandwidth_mhz(&self) -> f64 {
        self.max_frequency.mhz() - self.min_frequency.mhz()
    }
    
    /// Get the midpoint frequency of this range
    pub fn midpoint(&self) -> Frequency {
        Frequency::new((self.min_frequency.mhz() + self.max_frequency.mhz()) / 2.0)
    }
    
    /// Check if this frequency range overlaps with another frequency range
    pub fn overlaps_with(&self, other: &FrequencyRange) -> bool {
        self.min_frequency.mhz() <= other.max_frequency.mhz() && 
        self.max_frequency.mhz() >= other.min_frequency.mhz()
    }
}

impl fmt::Display for FrequencyRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} - {} ({})", self.min_frequency, self.max_frequency, self.band)
    }
} 