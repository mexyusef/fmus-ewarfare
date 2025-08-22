//! Combat outcome module
//!
//! Defines structures and functions for representing the outcome of combat engagements.

/// Represents the outcome of a combat engagement
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CombatOutcome {
    /// Name of the engagement this outcome is for
    pub engagement_name: String,
    
    /// Effectiveness score for blue forces (0.0 to 1.0)
    pub blue_effectiveness: f64,
    
    /// Effectiveness score for red forces (0.0 to 1.0)
    pub red_effectiveness: f64,
    
    /// Success rate of jamming operations (0.0 to 1.0)
    pub jamming_success_rate: f64,
    
    /// Success rate of detection operations (0.0 to 1.0)
    pub detection_success_rate: f64,
    
    /// Additional notes about the outcome
    pub notes: Vec<String>,
}

impl CombatOutcome {
    /// Create a new combat outcome
    pub fn new(engagement_name: &str) -> Self {
        CombatOutcome {
            engagement_name: engagement_name.to_string(),
            blue_effectiveness: 0.0,
            red_effectiveness: 0.0,
            jamming_success_rate: 0.0,
            detection_success_rate: 0.0,
            notes: Vec::new(),
        }
    }
    
    /// Determine which side was more effective
    pub fn winning_side(&self) -> String {
        if self.blue_effectiveness > self.red_effectiveness {
            "Blue".to_string()
        } else if self.red_effectiveness > self.blue_effectiveness {
            "Red".to_string()
        } else {
            "Draw".to_string()
        }
    }
    
    /// Calculate the margin of victory
    pub fn victory_margin(&self) -> f64 {
        (self.blue_effectiveness - self.red_effectiveness).abs()
    }
    
    /// Add a note to the outcome
    pub fn add_note(&mut self, note: &str) {
        self.notes.push(note.to_string());
    }
    
    /// Get a summary of the outcome
    pub fn summary(&self) -> String {
        format!(
            "Engagement: {}\nWinner: {}\nMargin: {:.2}\nJamming Success: {:.2}\nDetection Success: {:.2}",
            self.engagement_name,
            self.winning_side(),
            self.victory_margin(),
            self.jamming_success_rate,
            self.detection_success_rate
        )
    }
} 