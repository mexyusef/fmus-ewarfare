//! Effects of electronic warfare systems
//!
//! This module provides types and functionality for modeling the effects
//! of electronic warfare actions on target systems.

use serde::{Serialize, Deserialize};
use std::fmt;
use crate::ew::frequency::Frequency;
use crate::ew::power::PowerLevel;

/// Represents an effect of an electronic warfare action on a target
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Effect {
    /// The type of effect
    pub effect_type: EffectType,
    
    /// The effectiveness level (0.0 to 1.0)
    pub effectiveness: f64,
    
    /// Duration of the effect in seconds (None for indefinite/until countermeasured)
    pub duration_seconds: Option<f64>,
    
    /// Description of the effect
    pub description: String,

    /// Frequency at which the effect occurs (optional)
    pub frequency: Option<Frequency>,

    /// Range of the effect in kilometers (optional)
    pub range_km: Option<f64>,

    /// Power level used to generate this effect (optional)
    pub power_level: Option<PowerLevel>,
}

impl Effect {
    /// Create a new effect
    pub fn new(
        effect_type: EffectType,
        effectiveness: f64,
        duration_seconds: Option<f64>,
        description: impl Into<String>,
    ) -> Self {
        Effect {
            effect_type,
            effectiveness: effectiveness.min(1.0).max(0.0), // Clamp to 0.0-1.0
            duration_seconds,
            description: description.into(),
            frequency: None,
            range_km: None,
            power_level: None,
        }
    }

    /// Create a new effect with frequency
    pub fn with_frequency(mut self, frequency: Frequency) -> Self {
        self.frequency = Some(frequency);
        self
    }

    /// Create a new effect with range
    pub fn with_range(mut self, range_km: f64) -> Self {
        self.range_km = Some(range_km);
        self
    }

    /// Create a new effect with power level
    pub fn with_power(mut self, power_level: PowerLevel) -> Self {
        self.power_level = Some(power_level);
        self
    }
    
    /// Check if this effect is still active at the given time
    pub fn is_active(&self, elapsed_seconds: f64) -> bool {
        match self.duration_seconds {
            Some(duration) => elapsed_seconds < duration,
            None => true, // Indefinite duration
        }
    }
    
    /// Get the remaining duration in seconds, or None if indefinite
    pub fn remaining_duration(&self, elapsed_seconds: f64) -> Option<f64> {
        self.duration_seconds.map(|duration| (duration - elapsed_seconds).max(0.0))
    }
    
    /// Get a human-readable description of this effect's impact level
    pub fn impact_level_description(&self) -> &'static str {
        match self.effectiveness {
            e if e < 0.2 => "Minimal",
            e if e < 0.4 => "Moderate",
            e if e < 0.6 => "Significant",
            e if e < 0.8 => "Severe",
            _ => "Critical",
        }
    }
    
    /// Get a short summary of this effect
    pub fn summary(&self) -> String {
        format!(
            "{} ({}% effectiveness, {})",
            self.effect_type,
            (self.effectiveness * 100.0) as u32,
            match self.duration_seconds {
                Some(duration) => format!("{:.1} seconds", duration),
                None => "indefinite".to_string(),
            }
        )
    }

    /// Calculate jamming effectiveness against a target at a specific frequency and distance
    pub fn jamming_effectiveness(&self, target_frequency: &Frequency, target_power: f64, distance_km: f64) -> f64 {
        // Only applicable for jamming effects
        if !matches!(self.effect_type, EffectType::RadarJamming | EffectType::CommunicationsJamming | EffectType::NavigationJamming) {
            return 0.0;
        }

        let mut effectiveness = self.effectiveness;

        // Apply frequency proximity factor if we have frequency information
        if let Some(ref jammer_freq) = self.frequency {
            let freq_diff = (jammer_freq.hz() - target_frequency.hz()).abs();
            let freq_factor = if freq_diff < 1e6 { // Within 1 MHz
                1.0
            } else if freq_diff < 10e6 { // Within 10 MHz
                0.7
            } else if freq_diff < 100e6 { // Within 100 MHz
                0.3
            } else {
                0.1
            };
            effectiveness *= freq_factor;
        }

        // Apply power ratio factor if we have power information
        if let Some(ref jammer_power) = self.power_level {
            let power_ratio = jammer_power.output.watts() / target_power.max(1.0);
            let power_factor = (power_ratio / (1.0 + power_ratio)).min(1.0);
            effectiveness *= power_factor;
        }

        // Apply distance attenuation if we have range information
        if let Some(max_range) = self.range_km {
            if distance_km > max_range {
                return 0.0;
            }
            let distance_factor = 1.0 - (distance_km / max_range).powi(2);
            effectiveness *= distance_factor;
        }

        effectiveness.min(1.0).max(0.0)
    }

    /// Calculate detection probability for electronic support measures
    pub fn detection_probability(&self, signal_strength: f64, distance_km: f64) -> f64 {
        // This would be used for detection effects in electronic support systems
        let mut probability = self.effectiveness;

        // Apply distance attenuation if we have range information
        if let Some(max_range) = self.range_km {
            if distance_km > max_range {
                return 0.0;
            }
            let distance_factor = 1.0 - (distance_km / max_range);
            probability *= distance_factor;
        }

        // Apply signal strength factor (normalize signal strength to 0-1 range)
        let signal_factor = (signal_strength / 100.0).min(1.0).max(0.0);
        probability *= signal_factor;

        probability.min(1.0).max(0.0)
    }
}

impl fmt::Display for Effect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} impact ({})",
            self.effect_type,
            self.impact_level_description(),
            self.description
        )
    }
}

/// Types of electronic warfare effects
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EffectType {
    /// Jamming of communications
    CommunicationsJamming,
    
    /// Jamming of radar systems
    RadarJamming,
    
    /// Jamming of navigation systems
    NavigationJamming,
    
    /// Deception of radar systems
    RadarDeception,
    
    /// Deception of communications systems
    CommunicationsDeception,
    
    /// Deception of identification systems
    IdentificationDeception,
    
    /// Disruption of electronic systems
    ElectronicDisruption,
    
    /// Destruction of electronic systems
    ElectronicDestruction,
}

impl fmt::Display for EffectType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", match self {
            EffectType::CommunicationsJamming => "Communications Jamming",
            EffectType::RadarJamming => "Radar Jamming",
            EffectType::NavigationJamming => "Navigation Jamming",
            EffectType::RadarDeception => "Radar Deception",
            EffectType::CommunicationsDeception => "Communications Deception",
            EffectType::IdentificationDeception => "Identification Deception",
            EffectType::ElectronicDisruption => "Electronic Disruption",
            EffectType::ElectronicDestruction => "Electronic Destruction",
        })
    }
}

/// A collection of effects from electronic warfare actions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectSet {
    /// The effects in this set
    pub effects: Vec<Effect>,
    
    /// The elapsed time in seconds since these effects were applied
    pub elapsed_seconds: f64,
}

impl EffectSet {
    /// Create a new empty effect set
    pub fn new() -> Self {
        EffectSet {
            effects: Vec::new(),
            elapsed_seconds: 0.0,
        }
    }
    
    /// Add an effect to this set
    pub fn add_effect(&mut self, effect: Effect) {
        self.effects.push(effect);
    }
    
    /// Update the elapsed time
    pub fn update_time(&mut self, delta_seconds: f64) {
        self.elapsed_seconds += delta_seconds;
    }
    
    /// Get all currently active effects
    pub fn active_effects(&self) -> Vec<&Effect> {
        self.effects
            .iter()
            .filter(|effect| effect.is_active(self.elapsed_seconds))
            .collect()
    }
    
    /// Get the combined effectiveness for a specific effect type
    pub fn combined_effectiveness(&self, effect_type: EffectType) -> f64 {
        let active = self.active_effects();
        
        // Find all active effects of the requested type
        let matching_effects: Vec<&Effect> = active
            .iter()
            .filter(|effect| effect.effect_type == effect_type)
            .copied()
            .collect();
        
        if matching_effects.is_empty() {
            return 0.0;
        }
        
        // Combine using a diminishing returns model
        // The more effects we have, the higher the effectiveness, but with diminishing returns
        let mut combined = 0.0;
        for (i, effect) in matching_effects.iter().enumerate() {
            // Each subsequent effect contributes less
            let contribution = effect.effectiveness / (1.0 + i as f64);
            combined += contribution;
        }
        
        // Cap at 1.0
        combined.min(1.0)
    }
    
    /// Clear expired effects
    pub fn clear_expired(&mut self) {
        self.effects.retain(|effect| effect.is_active(self.elapsed_seconds));
    }
}

impl Default for EffectSet {
    fn default() -> Self {
        Self::new()
    }
} 