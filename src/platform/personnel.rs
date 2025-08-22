use serde::{Serialize, Deserialize};
use super::PlatformTrait;
use super::PlatformCapabilities;

/// Personnel platform (individual soldier or operator)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Personnel {
    /// Name or identifier of the personnel
    pub name: String,
    
    /// Country of origin
    pub country: String,
    
    /// Type of personnel (infantry, operator, etc.)
    pub personnel_type: String,
    
    /// Training level (0.0 = untrained, 1.0 = elite)
    pub training_level: f64,
    
    /// Platform capabilities
    pub capabilities: PersonnelCapabilities,
}

impl Personnel {
    /// Create new personnel
    pub fn new(name: &str, country: &str, personnel_type: &str) -> Self {
        Personnel {
            name: name.to_string(),
            country: country.to_string(),
            personnel_type: personnel_type.to_string(),
            training_level: 0.5, // Default average training
            capabilities: PersonnelCapabilities::default(),
        }
    }
    
    /// Set the training level
    pub fn with_training_level(mut self, training_level: f64) -> Self {
        self.training_level = training_level.clamp(0.0, 1.0);
        self
    }
    
    /// Set the capabilities of the personnel
    pub fn with_capabilities(mut self, capabilities: PersonnelCapabilities) -> Self {
        self.capabilities = capabilities;
        self
    }
}

impl PlatformTrait for Personnel {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn country(&self) -> &str {
        &self.country
    }
    
    fn max_payload_kg(&self) -> f64 {
        self.capabilities.platform_capabilities.max_payload_kg
    }
    
    fn available_power_kw(&self) -> f64 {
        self.capabilities.platform_capabilities.available_power_kw
    }
    
    fn can_operate_at_altitude(&self, altitude_meters: f64) -> bool {
        altitude_meters >= self.capabilities.platform_capabilities.min_altitude_meters &&
        altitude_meters <= self.capabilities.platform_capabilities.max_altitude_meters
    }
    
    fn max_range_km(&self) -> f64 {
        self.capabilities.platform_capabilities.max_range_km
    }
    
    fn max_speed_kmh(&self) -> f64 {
        self.capabilities.platform_capabilities.max_speed_kmh
    }
}

/// Personnel platform capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonnelCapabilities {
    /// Common platform capabilities
    pub platform_capabilities: PlatformCapabilities,
    
    /// Endurance in hours
    pub endurance_hours: f64,
    
    /// Electronic warfare training level (0.0 = none, 1.0 = expert)
    pub ew_training: f64,
    
    /// Number of carried EW devices
    pub carried_devices: u32,
}

impl Default for PersonnelCapabilities {
    fn default() -> Self {
        PersonnelCapabilities {
            platform_capabilities: PlatformCapabilities {
                max_payload_kg: 30.0,
                available_power_kw: 0.2,
                max_altitude_meters: 5000.0, // High altitude operation
                min_altitude_meters: -50.0,  // Underwater operations
                max_range_km: 50.0,
                max_speed_kmh: 25.0,
                stealth_factor: 0.7,
            },
            endurance_hours: 48.0,
            ew_training: 0.5,
            carried_devices: 2,
        }
    }
} 