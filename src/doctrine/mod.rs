//! Doctrine module
//!
//! This module provides types and functionality for modeling military doctrines
//! specifically related to electronic warfare.

pub mod rules;
pub mod tactics;
pub mod strategy;

pub use rules::Rule;
pub use tactics::Tactic;
pub use strategy::Strategy;

/// Doctrine that governs electronic warfare operations
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Doctrine {
    /// Name of the doctrine
    pub name: String,
    
    /// Country or organization that developed the doctrine
    pub originator: String,

    /// Type of doctrine (offensive, defensive, etc.)
    pub doctrine_type: String,

    /// Organization that uses this doctrine
    pub organization: String,

    /// Domain this doctrine applies to (air, land, sea, space, cyber)
    pub domain: String,

    /// Effectiveness rating (0.0 to 1.0)
    pub effectiveness: f64,

    /// Scenarios where this doctrine is applicable
    pub applicable_scenarios: Vec<String>,

    /// Rules that make up the doctrine
    pub rules: Vec<rules::Rule>,

    /// Tactics that implement the doctrine
    pub tactics: Vec<tactics::Tactic>,

    /// Strategic principles
    pub strategies: Vec<strategy::Strategy>,
}

impl Doctrine {
    /// Create a new doctrine
    pub fn new(name: &str, originator: &str) -> Self {
        Doctrine {
            name: name.to_string(),
            originator: originator.to_string(),
            doctrine_type: "General".to_string(),
            organization: originator.to_string(),
            domain: "Multi-Domain".to_string(),
            effectiveness: 0.5,
            applicable_scenarios: Vec::new(),
            rules: Vec::new(),
            tactics: Vec::new(),
            strategies: Vec::new(),
        }
    }
    
    /// Add a rule to the doctrine
    pub fn add_rule(&mut self, rule: rules::Rule) {
        self.rules.push(rule);
    }
    
    /// Add a tactic to the doctrine
    pub fn add_tactic(&mut self, tactic: tactics::Tactic) {
        self.tactics.push(tactic);
    }
    
    /// Add a strategy to the doctrine
    pub fn add_strategy(&mut self, strategy: strategy::Strategy) {
        self.strategies.push(strategy);
    }
    
    /// Apply the doctrine to a given situation
    pub fn apply(&self, situation: &str) -> Vec<String> {
        // Placeholder for actual application logic
        vec![
            format!("Applying {} doctrine to situation: {}", self.name, situation),
            format!("Using {} rules, {} tactics, and {} strategies",
                self.rules.len(),
                self.tactics.len(),
                self.strategies.len()
            )
        ]
    }
} 