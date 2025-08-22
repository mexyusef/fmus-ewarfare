//! Doctrine tactics module
//!
//! Defines tactics for electronic warfare operations.

use super::rules::Context;

/// Categories of electronic warfare tactics
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TacticCategory {
    /// Jamming tactics
    Jamming,
    
    /// Deception tactics
    Deception,
    
    /// Electronic intelligence tactics
    ELINT,
    
    /// Electronic protection tactics
    Protection,
    
    /// Combined tactics
    Combined,
}

/// A tactic for electronic warfare operations
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Tactic {
    /// Name of the tactic
    pub name: String,
    
    /// Description of the tactic
    pub description: String,
    
    /// Category of the tactic
    pub category: TacticCategory,
    
    /// Context in which the tactic is used
    pub context: Context,
    
    /// Effectiveness rating (0.0 to 1.0)
    pub effectiveness: f64,
    
    /// Resource requirements (0.0 to 1.0)
    pub resource_requirements: f64,
    
    /// Step-by-step procedure for implementing the tactic
    pub procedure: Vec<String>,
}

impl Tactic {
    /// Create a new tactic
    pub fn new(name: &str, description: &str, category: TacticCategory, context: Context) -> Self {
        Tactic {
            name: name.to_string(),
            description: description.to_string(),
            category,
            context,
            effectiveness: 0.5, // Default medium effectiveness
            resource_requirements: 0.5, // Default medium resource requirements
            procedure: Vec::new(),
        }
    }
    
    /// Set the effectiveness of the tactic
    pub fn with_effectiveness(mut self, effectiveness: f64) -> Self {
        self.effectiveness = effectiveness.clamp(0.0, 1.0);
        self
    }
    
    /// Set the resource requirements of the tactic
    pub fn with_resource_requirements(mut self, resource_requirements: f64) -> Self {
        self.resource_requirements = resource_requirements.clamp(0.0, 1.0);
        self
    }
    
    /// Add a step to the procedure
    pub fn add_procedure_step(&mut self, step: &str) {
        self.procedure.push(step.to_string());
    }
    
    /// Calculate the cost-effectiveness ratio
    pub fn cost_effectiveness_ratio(&self) -> f64 {
        if self.resource_requirements == 0.0 {
            f64::INFINITY
        } else {
            self.effectiveness / self.resource_requirements
        }
    }
    
    /// Get a summary of the tactic
    pub fn summary(&self) -> String {
        format!(
            "Tactic: {}\nCategory: {:?}\nContext: {:?}\nEffectiveness: {:.2}\nResource Requirements: {:.2}\nCost-Effectiveness: {:.2}\nDescription: {}",
            self.name,
            self.category,
            self.context,
            self.effectiveness,
            self.resource_requirements,
            self.cost_effectiveness_ratio(),
            self.description
        )
    }
} 