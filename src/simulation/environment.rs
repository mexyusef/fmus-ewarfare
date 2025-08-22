//! Simulation environment module
//!
//! Defines the environment in which electronic warfare simulations take place.

/// Weather conditions for a simulation
#[derive(Debug, Clone, Copy)]
pub enum Weather {
    /// Clear weather
    Clear,
    
    /// Light clouds
    LightClouds,
    
    /// Heavy clouds
    HeavyClouds,
    
    /// Rain
    Rain,
    
    /// Heavy rain or storm
    Storm,
    
    /// Snow
    Snow,
    
    /// Fog
    Fog,
}

/// Terrain types for a simulation
#[derive(Debug, Clone, Copy)]
pub enum Terrain {
    /// Flat terrain
    Flat,
    
    /// Hilly terrain
    Hilly,
    
    /// Mountainous terrain
    Mountainous,
    
    /// Urban terrain
    Urban,
    
    /// Forest terrain
    Forest,
    
    /// Desert terrain
    Desert,
    
    /// Maritime (ocean) terrain
    Maritime,
}

/// Environment for a simulation
#[derive(Debug, Clone)]
pub struct Environment {
    /// Weather conditions
    pub weather: Weather,
    
    /// Terrain type
    pub terrain: Terrain,
    
    /// Temperature in degrees Celsius
    pub temperature_celsius: f64,
    
    /// Humidity percentage (0.0 to 1.0)
    pub humidity: f64,
    
    /// Wind speed in meters per second
    pub wind_speed_mps: f64,
    
    /// Atmospheric pressure in hPa
    pub pressure_hpa: f64,
    
    /// Background electromagnetic noise level (0.0 to 1.0)
    pub em_noise_level: f64,
    
    /// Day/night cycle (0.0 = night, 1.0 = day)
    pub daylight_level: f64,
}

impl Default for Environment {
    fn default() -> Self {
        Environment {
            weather: Weather::Clear,
            terrain: Terrain::Flat,
            temperature_celsius: 20.0,
            humidity: 0.5,
            wind_speed_mps: 2.0,
            pressure_hpa: 1013.0,
            em_noise_level: 0.1,
            daylight_level: 1.0,
        }
    }
}

impl Environment {
    /// Create a new environment with default settings
    pub fn new() -> Self {
        Environment::default()
    }
    
    /// Set the weather conditions
    pub fn with_weather(mut self, weather: Weather) -> Self {
        self.weather = weather;
        self
    }
    
    /// Set the terrain type
    pub fn with_terrain(mut self, terrain: Terrain) -> Self {
        self.terrain = terrain;
        self
    }
    
    /// Set the temperature
    pub fn with_temperature(mut self, temperature_celsius: f64) -> Self {
        self.temperature_celsius = temperature_celsius;
        self
    }
    
    /// Set the humidity
    pub fn with_humidity(mut self, humidity: f64) -> Self {
        self.humidity = humidity.clamp(0.0, 1.0);
        self
    }
    
    /// Set the wind speed
    pub fn with_wind_speed(mut self, wind_speed_mps: f64) -> Self {
        self.wind_speed_mps = wind_speed_mps.max(0.0);
        self
    }
    
    /// Set the atmospheric pressure
    pub fn with_pressure(mut self, pressure_hpa: f64) -> Self {
        self.pressure_hpa = pressure_hpa.max(0.0);
        self
    }
    
    /// Set the electromagnetic noise level
    pub fn with_em_noise(mut self, em_noise_level: f64) -> Self {
        self.em_noise_level = em_noise_level.clamp(0.0, 1.0);
        self
    }
    
    /// Set the daylight level
    pub fn with_daylight(mut self, daylight_level: f64) -> Self {
        self.daylight_level = daylight_level.clamp(0.0, 1.0);
        self
    }
    
    /// Calculate the propagation factor for electromagnetic signals
    /// based on environmental conditions (0.0 to 1.0)
    pub fn calculate_propagation_factor(&self) -> f64 {
        // Base propagation factor
        let mut factor = 1.0;
        
        // Adjust for weather
        factor *= match self.weather {
            Weather::Clear => 1.0,
            Weather::LightClouds => 0.95,
            Weather::HeavyClouds => 0.9,
            Weather::Rain => 0.8,
            Weather::Storm => 0.6,
            Weather::Snow => 0.75,
            Weather::Fog => 0.7,
        };
        
        // Adjust for terrain
        factor *= match self.terrain {
            Terrain::Flat => 1.0,
            Terrain::Hilly => 0.85,
            Terrain::Mountainous => 0.7,
            Terrain::Urban => 0.6,
            Terrain::Forest => 0.75,
            Terrain::Desert => 0.9,
            Terrain::Maritime => 1.2, // Better propagation over water
        };
        
        // Adjust for humidity (high humidity can attenuate some frequencies)
        factor *= 1.0 - (self.humidity * 0.1);
        
        // Adjust for electromagnetic noise
        factor *= 1.0 - (self.em_noise_level * 0.5);
        
        // Ensure the result is within bounds
        factor.clamp(0.1, 1.2)
    }
} 