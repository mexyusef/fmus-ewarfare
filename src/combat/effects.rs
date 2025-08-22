//! Combat effects module
//!
//! Defines structures and functions for representing the effects of electronic warfare
//! during combat.

use crate::ew::effect::Effect;
use crate::platform::Platform;

/// Represents an electronic warfare effect during combat
#[derive(Debug, Clone)]
pub struct CombatEffect {
    /// The EW effect
    pub effect: Effect,
    
    /// The source platform
    pub source: Platform,
    
    /// The target platform
    pub target: Platform,
    
    /// Effectiveness of the effect (0.0 to 1.0)
    pub effectiveness: f64,
    
    /// Duration of the effect in seconds
    pub duration_seconds: f64,
    
    /// Time at which the effect begins
    pub start_time_seconds: f64,
}

impl CombatEffect {
    /// Create a new combat effect
    pub fn new(effect: Effect, source: Platform, target: Platform) -> Self {
        CombatEffect {
            effect,
            source,
            target,
            effectiveness: 0.5, // Default medium effectiveness
            duration_seconds: 10.0, // Default 10 seconds
            start_time_seconds: 0.0, // Default start at beginning
        }
    }
    
    /// Set the effectiveness of the effect
    pub fn with_effectiveness(mut self, effectiveness: f64) -> Self {
        self.effectiveness = effectiveness.clamp(0.0, 1.0);
        self
    }
    
    /// Set the duration of the effect
    pub fn with_duration(mut self, duration_seconds: f64) -> Self {
        self.duration_seconds = duration_seconds;
        self
    }
    
    /// Set the start time of the effect
    pub fn with_start_time(mut self, start_time_seconds: f64) -> Self {
        self.start_time_seconds = start_time_seconds;
        self
    }
    
    /// Check if the effect is active at the given time
    pub fn is_active_at(&self, time_seconds: f64) -> bool {
        time_seconds >= self.start_time_seconds && 
        time_seconds < (self.start_time_seconds + self.duration_seconds)
    }
    
    /// Get the end time of the effect
    pub fn end_time(&self) -> f64 {
        self.start_time_seconds + self.duration_seconds
    }
    
    /// Calculate the impact of this effect at a specific time
    pub fn impact_at(&self, time_seconds: f64) -> f64 {
        if self.is_active_at(time_seconds) {
            self.effectiveness
        } else {
            0.0
        }
    }
} 