use serde::{Serialize, Deserialize};
use super::PlatformTrait;
use super::PlatformCapabilities;

/// Ground vehicle platform
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroundVehicle {
    /// Name of the ground vehicle
    pub name: String,
    
    /// Country of origin
    pub country: String,
    
    /// Type of ground vehicle (tank, APC, IFV, etc.)
    pub vehicle_type: String,
    
    /// Weight in tons
    pub weight_tons: f64,
    
    /// Platform capabilities
    pub capabilities: GroundVehicleCapabilities,
}

impl GroundVehicle {
    /// Create a new ground vehicle
    pub fn new(name: &str, country: &str, vehicle_type: &str, weight_tons: f64) -> Self {
        GroundVehicle {
            name: name.to_string(),
            country: country.to_string(),
            vehicle_type: vehicle_type.to_string(),
            weight_tons,
            capabilities: GroundVehicleCapabilities::default(),
        }
    }
    
    /// Set the capabilities of the ground vehicle
    pub fn with_capabilities(mut self, capabilities: GroundVehicleCapabilities) -> Self {
        self.capabilities = capabilities;
        self
    }
}

impl PlatformTrait for GroundVehicle {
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
        altitude_meters <= self.capabilities.max_operating_elevation_m
    }
    
    fn max_range_km(&self) -> f64 {
        self.capabilities.platform_capabilities.max_range_km
    }
    
    fn max_speed_kmh(&self) -> f64 {
        self.capabilities.platform_capabilities.max_speed_kmh
    }
}

/// Ground vehicle platform capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroundVehicleCapabilities {
    /// Common platform capabilities
    pub platform_capabilities: PlatformCapabilities,
    
    /// Armor thickness in mm
    pub armor_thickness_mm: f64,
    
    /// Off-road capability (0.0 = poor, 1.0 = excellent)
    pub off_road_capability: f64,
    
    /// Maximum operating elevation in meters
    pub max_operating_elevation_m: f64,
}

impl Default for GroundVehicleCapabilities {
    fn default() -> Self {
        GroundVehicleCapabilities {
            platform_capabilities: PlatformCapabilities {
                max_payload_kg: 5000.0,
                available_power_kw: 100.0,
                max_altitude_meters: 3000.0,
                min_altitude_meters: 0.0,
                max_range_km: 500.0,
                max_speed_kmh: 70.0,
                stealth_factor: 0.1,
            },
            armor_thickness_mm: 100.0,
            off_road_capability: 0.7,
            max_operating_elevation_m: 3000.0,
        }
    }
} 