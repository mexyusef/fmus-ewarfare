use crate::platform::Platform;
use crate::ew::system::EWSystem;
use super::outcome::CombatOutcome;

/// Represents a single engagement between platforms with EW systems
#[derive(Debug, Clone)]
pub struct Engagement {
    /// Name of the engagement
    pub name: String,
    
    /// Description of the engagement
    pub description: String,
    
    /// Blue force platforms
    pub blue_platforms: Vec<EngagementPlatform>,
    
    /// Red force platforms
    pub red_platforms: Vec<EngagementPlatform>,
    
    /// Duration of the engagement in seconds
    pub duration_seconds: f64,
    
    /// Distance between forces in kilometers
    pub distance_km: f64,
}

/// A platform participating in an engagement
#[derive(Debug, Clone)]
pub struct EngagementPlatform {
    /// The platform
    pub platform: Platform,
    
    /// EW systems equipped by the platform
    pub ew_systems: Vec<EWSystem>,
}

impl Engagement {
    /// Create a new engagement
    pub fn new(name: &str, description: &str) -> Self {
        Engagement {
            name: name.to_string(),
            description: description.to_string(),
            blue_platforms: Vec::new(),
            red_platforms: Vec::new(),
            duration_seconds: 300.0, // Default 5 minutes
            distance_km: 10.0,       // Default 10km
        }
    }
    
    /// Add a blue force platform to the engagement
    pub fn add_blue_platform(&mut self, platform: Platform, ew_systems: Vec<EWSystem>) {
        self.blue_platforms.push(EngagementPlatform {
            platform,
            ew_systems,
        });
    }
    
    /// Add a red force platform to the engagement
    pub fn add_red_platform(&mut self, platform: Platform, ew_systems: Vec<EWSystem>) {
        self.red_platforms.push(EngagementPlatform {
            platform,
            ew_systems,
        });
    }
    
    /// Set the duration of the engagement
    pub fn set_duration(&mut self, duration_seconds: f64) {
        self.duration_seconds = duration_seconds;
    }
    
    /// Set the distance between forces
    pub fn set_distance(&mut self, distance_km: f64) {
        self.distance_km = distance_km;
    }
    
    /// Simulate the engagement and return an outcome
    pub fn simulate(&self) -> CombatOutcome {
        // Placeholder for actual simulation logic
        CombatOutcome {
            engagement_name: self.name.clone(),
            blue_effectiveness: 0.5,
            red_effectiveness: 0.5,
            jamming_success_rate: 0.5,
            detection_success_rate: 0.5,
            notes: vec!["Simulation not fully implemented".to_string()],
        }
    }
} 