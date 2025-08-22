use serde::{Serialize, Deserialize};
use super::PlatformTrait;
use super::PlatformCapabilities;

/// Fixed site platform
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixedSite {
    /// Name of the fixed site
    pub name: String,
    
    /// Country where the site is located
    pub country: String,
    
    /// Type of fixed site (radar station, command center, etc.)
    pub site_type: String,
    
    /// Size of the site in square meters
    pub size_sq_m: f64,
    
    /// Geographical coordinates (latitude, longitude)
    pub coordinates: (f64, f64),
    
    /// Platform capabilities
    pub capabilities: FixedSiteCapabilities,
}

impl FixedSite {
    /// Create a new fixed site
    pub fn new(name: &str, country: &str, site_type: &str) -> Self {
        FixedSite {
            name: name.to_string(),
            country: country.to_string(),
            site_type: site_type.to_string(),
            size_sq_m: 1000.0, // Default value
            coordinates: (0.0, 0.0), // Default coordinates
            capabilities: FixedSiteCapabilities::default(),
        }
    }
    
    /// Set the size of the site
    pub fn with_size(mut self, size_sq_m: f64) -> Self {
        self.size_sq_m = size_sq_m;
        self
    }
    
    /// Set the geographical coordinates
    pub fn with_coordinates(mut self, latitude: f64, longitude: f64) -> Self {
        self.coordinates = (latitude, longitude);
        self
    }
    
    /// Set the capabilities of the fixed site
    pub fn with_capabilities(mut self, capabilities: FixedSiteCapabilities) -> Self {
        self.capabilities = capabilities;
        self
    }
}

impl PlatformTrait for FixedSite {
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
        // Fixed sites operate at a fixed altitude (their elevation)
        (altitude_meters - self.capabilities.elevation_meters).abs() < 1.0
    }
    
    fn max_range_km(&self) -> f64 {
        self.capabilities.platform_capabilities.max_range_km
    }
    
    fn max_speed_kmh(&self) -> f64 {
        0.0 // Fixed sites don't move
    }
}

/// Fixed site platform capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixedSiteCapabilities {
    /// Common platform capabilities
    pub platform_capabilities: PlatformCapabilities,
    
    /// Elevation above sea level in meters
    pub elevation_meters: f64,
    
    /// Fortification level (0.0 = none, 1.0 = maximum)
    pub fortification_level: f64,
    
    /// Backup power capacity in kW
    pub backup_power_kw: f64,
}

impl Default for FixedSiteCapabilities {
    fn default() -> Self {
        FixedSiteCapabilities {
            platform_capabilities: PlatformCapabilities {
                max_payload_kg: 100000.0,
                available_power_kw: 5000.0,
                max_altitude_meters: 0.0,
                min_altitude_meters: 0.0,
                max_range_km: 0.0, // Doesn't move
                max_speed_kmh: 0.0, // Doesn't move
                stealth_factor: 0.05,
            },
            elevation_meters: 0.0,
            fortification_level: 0.5,
            backup_power_kw: 500.0,
        }
    }
} 