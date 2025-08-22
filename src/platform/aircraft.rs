//! Aircraft platform module
//!
//! This module provides types and functionality for modeling aircraft
//! platforms that can carry electronic warfare systems.

use crate::platform::{PlatformTrait, PlatformCapabilities};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Represents an aircraft platform
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Aircraft {
    /// Name/model of the aircraft
    pub model: String,
    
    /// Country of origin
    pub country: String,
    
    /// Aircraft capabilities
    pub capabilities: AircraftCapabilities,
    
    /// Aircraft type
    pub aircraft_type: AircraftType,
    
    /// Additional specifications
    pub specifications: HashMap<String, String>,
}

impl Aircraft {
    /// Create a new aircraft
    pub fn new(model: impl Into<String>, country: impl Into<String>, aircraft_type: AircraftType) -> Self {
        Aircraft {
            model: model.into(),
            country: country.into(),
            capabilities: AircraftCapabilities::default(),
            aircraft_type,
            specifications: HashMap::new(),
        }
    }
    
    /// Set the capabilities of this aircraft
    pub fn with_capabilities(mut self, capabilities: AircraftCapabilities) -> Self {
        self.capabilities = capabilities;
        self
    }
    
    /// Add a specification to this aircraft
    pub fn with_specification(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.specifications.insert(key.into(), value.into());
        self
    }
    
    /// Create an EA-18G Growler
    pub fn ea18g_growler() -> Self {
        let capabilities = AircraftCapabilities {
            platform_capabilities: PlatformCapabilities {
                max_payload_kg: 8_050.0,
                available_power_kw: 150.0,
                max_altitude_meters: 15_000.0,
                min_altitude_meters: 0.0,
                max_range_km: 2_346.0,
                max_speed_kmh: 1_900.0,
                stealth_factor: 0.3,
            },
            max_g: 7.5,
            crew: 2,
            ew_pod_hardpoints: 5,
        };
        
        Aircraft::new("EA-18G Growler", "USA", AircraftType::ElectronicWarfare)
            .with_capabilities(capabilities)
            .with_specification("Engine", "2× General Electric F414-GE-400 turbofans")
            .with_specification("Length", "18.31 m")
            .with_specification("Wingspan", "13.62 m")
            .with_specification("Height", "4.88 m")
    }
    
    /// Create an F-35 Lightning II
    pub fn f35(variant: &str) -> Self {
        let capabilities = AircraftCapabilities {
            platform_capabilities: PlatformCapabilities {
                max_payload_kg: 8_160.0,
                available_power_kw: 120.0,
                max_altitude_meters: 15_240.0,
                min_altitude_meters: 0.0,
                max_range_km: 2_200.0,
                max_speed_kmh: 1_930.0,
                stealth_factor: 0.9,
            },
            max_g: 9.0,
            crew: 1,
            ew_pod_hardpoints: 2,
        };
        
        Aircraft::new(format!("F-35 Lightning II {}", variant), "USA", AircraftType::Fighter)
            .with_capabilities(capabilities)
            .with_specification("Engine", "Pratt & Whitney F135 afterburning turbofan")
            .with_specification("Length", "15.67 m")
            .with_specification("Wingspan", "10.7 m")
            .with_specification("Height", "4.33 m")
    }
    
    /// Create a Su-35
    pub fn su35() -> Self {
        let capabilities = AircraftCapabilities {
            platform_capabilities: PlatformCapabilities {
                max_payload_kg: 8_000.0,
                available_power_kw: 100.0,
                max_altitude_meters: 18_000.0,
                min_altitude_meters: 0.0,
                max_range_km: 3_600.0,
                max_speed_kmh: 2_400.0,
                stealth_factor: 0.2,
            },
            max_g: 9.0,
            crew: 1,
            ew_pod_hardpoints: 2,
        };
        
        Aircraft::new("Su-35", "Russia", AircraftType::Fighter)
            .with_capabilities(capabilities)
            .with_specification("Engine", "2× Saturn AL-41F1S afterburning turbofans")
            .with_specification("Length", "21.9 m")
            .with_specification("Wingspan", "15.3 m")
            .with_specification("Height", "5.9 m")
    }
}

impl PlatformTrait for Aircraft {
    fn name(&self) -> &str {
        &self.model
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

/// Aircraft-specific capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AircraftCapabilities {
    /// Common platform capabilities
    pub platform_capabilities: PlatformCapabilities,
    
    /// Maximum G-load
    pub max_g: f64,
    
    /// Number of crew members
    pub crew: u8,
    
    /// Number of hardpoints for EW pods
    pub ew_pod_hardpoints: u8,
}

impl Default for AircraftCapabilities {
    fn default() -> Self {
        AircraftCapabilities {
            platform_capabilities: PlatformCapabilities::default(),
            max_g: 0.0,
            crew: 0,
            ew_pod_hardpoints: 0,
        }
    }
}

/// Types of aircraft
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AircraftType {
    /// Fighter aircraft
    Fighter,
    
    /// Bomber aircraft
    Bomber,
    
    /// Electronic warfare aircraft
    ElectronicWarfare,
    
    /// Transport aircraft
    Transport,
    
    /// Reconnaissance aircraft
    Reconnaissance,
    
    /// Tanker aircraft
    Tanker,
    
    /// Airborne early warning aircraft
    AEW,
    
    /// Maritime patrol aircraft
    MaritimePatrol,
    
    /// Attack helicopter
    AttackHelicopter,
    
    /// Transport helicopter
    TransportHelicopter,
} 