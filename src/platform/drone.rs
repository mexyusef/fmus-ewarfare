use serde::{Serialize, Deserialize};
use super::PlatformTrait;
use super::PlatformCapabilities;

/// Drone platform
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Drone {
    /// Name of the drone
    pub name: String,
    
    /// Country of origin
    pub country: String,
    
    /// Type of drone (UCAV, surveillance, etc.)
    pub drone_type: String,
    
    /// Wingspan in meters
    pub wingspan_meters: f64,
    
    /// Weight in kg
    pub weight_kg: f64,
    
    /// Platform capabilities
    pub capabilities: DroneCapabilities,
}

impl Drone {
    /// Create a new drone
    pub fn new(name: &str, country: &str, drone_type: &str, weight_kg: f64) -> Self {
        Drone {
            name: name.to_string(),
            country: country.to_string(),
            drone_type: drone_type.to_string(),
            wingspan_meters: 0.0, // Default value
            weight_kg,
            capabilities: DroneCapabilities::default(),
        }
    }
    
    /// Set the wingspan of the drone
    pub fn with_wingspan(mut self, wingspan_meters: f64) -> Self {
        self.wingspan_meters = wingspan_meters;
        self
    }
    
    /// Set the capabilities of the drone
    pub fn with_capabilities(mut self, capabilities: DroneCapabilities) -> Self {
        self.capabilities = capabilities;
        self
    }
}

impl PlatformTrait for Drone {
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

/// Drone platform capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DroneCapabilities {
    /// Common platform capabilities
    pub platform_capabilities: PlatformCapabilities,
    
    /// Endurance in hours
    pub endurance_hours: f64,
    
    /// Radar cross-section in square meters
    pub radar_cross_section_m2: f64,
    
    /// Autonomous operation capability (0.0 = fully manual, 1.0 = fully autonomous)
    pub autonomy_level: f64,
}

impl Default for DroneCapabilities {
    fn default() -> Self {
        DroneCapabilities {
            platform_capabilities: PlatformCapabilities {
                max_payload_kg: 100.0,
                available_power_kw: 10.0,
                max_altitude_meters: 10000.0,
                min_altitude_meters: 0.0,
                max_range_km: 2000.0,
                max_speed_kmh: 300.0,
                stealth_factor: 0.6,
            },
            endurance_hours: 24.0,
            radar_cross_section_m2: 0.5,
            autonomy_level: 0.8,
        }
    }
}