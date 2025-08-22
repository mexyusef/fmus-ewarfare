use serde::{Serialize, Deserialize};
use super::PlatformTrait;
use super::PlatformCapabilities;

/// Ship platform
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ship {
    /// Name of the ship
    pub name: String,
    
    /// Country of origin
    pub country: String,
    
    /// Type of ship (destroyer, cruiser, carrier, etc.)
    pub ship_type: String,
    
    /// Displacement in tons
    pub displacement_tons: f64,
    
    /// Length in meters
    pub length_meters: f64,
    
    /// Platform capabilities
    pub capabilities: ShipCapabilities,
}

impl Ship {
    /// Create a new ship
    pub fn new(name: &str, country: &str, ship_type: &str, displacement_tons: f64) -> Self {
        Ship {
            name: name.to_string(),
            country: country.to_string(),
            ship_type: ship_type.to_string(),
            displacement_tons,
            length_meters: 0.0, // Default
            capabilities: ShipCapabilities::default(),
        }
    }
    
    /// Set the length of the ship
    pub fn with_length(mut self, length_meters: f64) -> Self {
        self.length_meters = length_meters;
        self
    }
    
    /// Set the capabilities of the ship
    pub fn with_capabilities(mut self, capabilities: ShipCapabilities) -> Self {
        self.capabilities = capabilities;
        self
    }
}

impl PlatformTrait for Ship {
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
    
    fn can_operate_at_altitude(&self, _altitude_meters: f64) -> bool {
        _altitude_meters == 0.0 // Ships operate at sea level
    }
    
    fn max_range_km(&self) -> f64 {
        self.capabilities.platform_capabilities.max_range_km
    }
    
    fn max_speed_kmh(&self) -> f64 {
        self.capabilities.platform_capabilities.max_speed_kmh
    }
}

/// Ship platform capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShipCapabilities {
    /// Common platform capabilities
    pub platform_capabilities: PlatformCapabilities,
    
    /// Radar cross-section in square meters
    pub radar_cross_section_m2: f64,
    
    /// Number of weapon systems
    pub weapon_systems_count: u32,
    
    /// Maximum number of aircraft that can be carried (for carriers)
    pub max_aircraft: Option<u32>,
}

impl Default for ShipCapabilities {
    fn default() -> Self {
        ShipCapabilities {
            platform_capabilities: PlatformCapabilities {
                max_payload_kg: 5000000.0,
                available_power_kw: 10000.0,
                max_altitude_meters: 0.0,
                min_altitude_meters: 0.0,
                max_range_km: 10000.0,
                max_speed_kmh: 55.0,
                stealth_factor: 0.2,
            },
            radar_cross_section_m2: 1000.0,
            weapon_systems_count: 10,
            max_aircraft: None,
        }
    }
} 