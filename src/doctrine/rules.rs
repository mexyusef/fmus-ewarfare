//! Doctrine rules module
//!
//! Defines rules that govern electronic warfare operations according to specific doctrines.

/// Priority level for rules
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Priority {
    /// Critical priority - must be followed
    Critical,
    
    /// High priority - strongly recommended
    High,
    
    /// Medium priority - recommended
    Medium,
    
    /// Low priority - optional
    Low,
}

/// Rule applicability context
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Context {
    /// Offensive operations
    Offensive,
    
    /// Defensive operations
    Defensive,
    
    /// Intelligence gathering
    Intelligence,
    
    /// Any context
    Any,
}

/// Rule that defines how electronic warfare should be conducted
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Rule {
    /// Name of the rule
    pub name: String,
    
    /// Description of the rule
    pub description: String,
    
    /// Priority level of the rule
    pub priority: Priority,
    
    /// Context in which the rule applies
    pub context: Context,
    
    /// Conditions that must be met for the rule to apply
    pub conditions: Vec<String>,
    
    /// Actions to take when the rule applies
    pub actions: Vec<String>,
}

impl Rule {
    /// Create a new rule
    pub fn new(name: &str, description: &str, priority: Priority, context: Context) -> Self {
        Rule {
            name: name.to_string(),
            description: description.to_string(),
            priority,
            context,
            conditions: Vec::new(),
            actions: Vec::new(),
        }
    }
    
    /// Add a condition to the rule
    pub fn add_condition(&mut self, condition: &str) {
        self.conditions.push(condition.to_string());
    }
    
    /// Add an action to the rule
    pub fn add_action(&mut self, action: &str) {
        self.actions.push(action.to_string());
    }
    
    /// Check if the rule applies in the given context
    pub fn applies_in_context(&self, context: &Context) -> bool {
        self.context == *context || self.context == Context::Any
    }
    
    /// Get a summary of the rule
    pub fn summary(&self) -> String {
        format!(
            "Rule: {}\nPriority: {:?}\nContext: {:?}\nDescription: {}\nConditions: {}\nActions: {}",
            self.name,
            self.priority,
            self.context,
            self.description,
            self.conditions.join(", "),
            self.actions.join(", ")
        )
    }
} 