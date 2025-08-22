//! Combat module
//!
//! This module provides types and functionality for modeling combat scenarios
//! involving electronic warfare systems.

pub mod engagement;
pub mod outcome;
pub mod effects;
pub mod mission;
pub mod force;

pub use engagement::Engagement;
pub use outcome::CombatOutcome;
pub use effects::CombatEffect;
pub use mission::{Mission, MissionType, Objective, Force, Environment};
pub use force::ForceComposition;

/// Combat system that manages engagements and outcomes
#[derive(Debug)]
pub struct CombatSystem {
    /// Active engagements being simulated
    engagements: Vec<Engagement>,
}

impl CombatSystem {
    /// Create a new combat system
    pub fn new() -> Self {
        CombatSystem {
            engagements: Vec::new(),
        }
    }
    
    /// Add an engagement to the combat system
    pub fn add_engagement(&mut self, engagement: Engagement) {
        self.engagements.push(engagement);
    }
    
    /// Simulate all engagements and return outcomes
    pub fn simulate(&self) -> Vec<CombatOutcome> {
        self.engagements.iter()
            .map(|engagement| engagement.simulate())
            .collect()
    }
} 