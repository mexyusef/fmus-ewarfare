//! Doctrine strategy module
//!
//! Defines strategic approaches to electronic warfare operations.

use super::rules::Context;
use super::tactics::Tactic;

/// Strategic approaches to electronic warfare
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StrategicApproach {
    /// Proactive approach - taking the initiative
    Proactive,
    
    /// Reactive approach - responding to threats
    Reactive,
    
    /// Balanced approach - mix of proactive and reactive
    Balanced,
    
    /// Asymmetric approach - using unconventional methods
    Asymmetric,
    
    /// Defensive approach - focused on protection
    Defensive,
}

/// A strategy for electronic warfare operations
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Strategy {
    /// Name of the strategy
    pub name: String,
    
    /// Description of the strategy
    pub description: String,
    
    /// Strategic approach
    pub approach: StrategicApproach,
    
    /// Context in which the strategy is applied
    pub context: Context,
    
    /// Tactics that implement this strategy
    pub tactics: Vec<Tactic>,
    
    /// Long-term goals of the strategy
    pub goals: Vec<String>,
    
    /// Required capabilities for implementing the strategy
    pub required_capabilities: Vec<String>,
}

impl Strategy {
    /// Create a new strategy
    pub fn new(name: &str, description: &str, approach: StrategicApproach, context: Context) -> Self {
        Strategy {
            name: name.to_string(),
            description: description.to_string(),
            approach,
            context,
            tactics: Vec::new(),
            goals: Vec::new(),
            required_capabilities: Vec::new(),
        }
    }
    
    /// Add a tactic to the strategy
    pub fn add_tactic(&mut self, tactic: Tactic) {
        self.tactics.push(tactic);
    }
    
    /// Add a goal to the strategy
    pub fn add_goal(&mut self, goal: &str) {
        self.goals.push(goal.to_string());
    }
    
    /// Add a required capability to the strategy
    pub fn add_required_capability(&mut self, capability: &str) {
        self.required_capabilities.push(capability.to_string());
    }
    
    /// Check if the strategy is applicable in the given context
    pub fn is_applicable_in(&self, context: &Context) -> bool {
        self.context == *context || self.context == Context::Any
    }
    
    /// Calculate the overall effectiveness of the strategy based on its tactics
    pub fn overall_effectiveness(&self) -> f64 {
        if self.tactics.is_empty() {
            0.0
        } else {
            self.tactics.iter().map(|t| t.effectiveness).sum::<f64>() / self.tactics.len() as f64
        }
    }
    
    /// Get a summary of the strategy
    pub fn summary(&self) -> String {
        format!(
            "Strategy: {}\nApproach: {:?}\nContext: {:?}\nEffectiveness: {:.2}\nTactics: {}\nGoals: {}\nRequired Capabilities: {}\nDescription: {}",
            self.name,
            self.approach,
            self.context,
            self.overall_effectiveness(),
            self.tactics.len(),
            self.goals.join(", "),
            self.required_capabilities.join(", "),
            self.description
        )
    }
} 