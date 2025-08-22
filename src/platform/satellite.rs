use serde::{Serialize, Deserialize};
use super::PlatformTrait;
use super::PlatformCapabilities;

/// Satellite platform
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Satellite {
    /// Name of the satellite
    pub name: String,
    
    /// Country of origin
    pub country: String,
    
    /// Type of satellite (communications, reconnaissance, etc.)
    pub satellite_type: String,
    
    /// Orbit type (LEO, MEO, GEO, etc.)
    pub orbit_type: String,
    
    /// Altitude in kilometers
    pub altitude_km: f64,
    
    /// Platform capabilities
    pub capabilities: SatelliteCapabilities,
}

impl Satellite {
    /// Create a new satellite
    pub fn new(name: &str, country: &str, satellite_type: &str, orbit_type: &str, altitude_km: f64) -> Self {
        Satellite {
            name: name.to_string(),
            country: country.to_string(),
            satellite_type: satellite_type.to_string(),
            orbit_type: orbit_type.to_string(),
            altitude_km,
            capabilities: SatelliteCapabilities::default(),
        }
    }
    
    /// Set the capabilities of the satellite
    pub fn with_capabilities(mut self, capabilities: SatelliteCapabilities) -> Self {
        self.capabilities = capabilities;
        self
    }
}

impl PlatformTrait for Satellite {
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
        // Satellites operate at their specific orbital altitude
        (altitude_meters / 1000.0 - self.altitude_km).abs() < 1.0
    }
    
    fn max_range_km(&self) -> f64 {
        self.capabilities.platform_capabilities.max_range_km
    }
    
    fn max_speed_kmh(&self) -> f64 {
        self.capabilities.platform_capabilities.max_speed_kmh
    }
}

/// Satellite platform capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SatelliteCapabilities {
    /// Common platform capabilities
    pub platform_capabilities: PlatformCapabilities,
    
    /// Orbital period in minutes
    pub orbital_period_minutes: f64,
    
    /// Data transmission rate in Mbps
    pub data_rate_mbps: f64,
    
    /// Operational lifetime in years
    pub lifetime_years: f64,
    
    /// Field of view in degrees
    pub field_of_view_degrees: f64,
}

impl Default for SatelliteCapabilities {
    fn default() -> Self {
        SatelliteCapabilities {
            platform_capabilities: PlatformCapabilities {
                max_payload_kg: 500.0,
                available_power_kw: 5.0,
                max_altitude_meters: 36000000.0, // GEO orbit
                min_altitude_meters: 200000.0,   // LEO orbit
                max_range_km: 0.0,  // N/A for satellites
                max_speed_kmh: 28000.0, // Orbital velocity
                stealth_factor: 0.2,
            },
            orbital_period_minutes: 90.0, // Typical LEO
            data_rate_mbps: 100.0,
            lifetime_years: 10.0,
            field_of_view_degrees: 120.0,
        }
    }
} 