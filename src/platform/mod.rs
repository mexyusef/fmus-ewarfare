//! Platform module
//!
//! This module provides types and functionality for modeling different platforms
//! that can carry electronic warfare systems.

pub mod aircraft;
pub mod ship;
pub mod ground_vehicle;
pub mod fixed_site;
pub mod drone;
pub mod satellite;
pub mod personnel;

pub use aircraft::Aircraft;
pub use ship::Ship;
pub use ground_vehicle::GroundVehicle;
pub use fixed_site::FixedSite;
pub use drone::Drone;
pub use satellite::Satellite;
pub use personnel::Personnel;

/// Common platform types
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum Platform {
    /// Aircraft platform
    Aircraft(Aircraft),
    
    /// Ship platform
    Ship(Ship),
    
    /// Ground vehicle platform
    GroundVehicle(GroundVehicle),
    
    /// Fixed site platform
    FixedSite(FixedSite),
    
    /// Drone platform
    Drone(Drone),
    
    /// Satellite platform
    Satellite(Satellite),
    
    /// Personnel-carried platform
    Personnel(Personnel),
}

/// Common trait for all platforms
pub trait PlatformTrait {
    /// Get the name of the platform
    fn name(&self) -> &str;
    
    /// Get the country of origin
    fn country(&self) -> &str;
    
    /// Get the maximum payload capacity in kg
    fn max_payload_kg(&self) -> f64;
    
    /// Get the maximum electrical power available for EW systems in kW
    fn available_power_kw(&self) -> f64;
    
    /// Check if the platform can operate at the given altitude in meters
    fn can_operate_at_altitude(&self, altitude_meters: f64) -> bool;
    
    /// Get the maximum operational range in km
    fn max_range_km(&self) -> f64;
    
    /// Get the maximum speed in km/h
    fn max_speed_kmh(&self) -> f64;
}

/// Common capabilities for platforms
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PlatformCapabilities {
    /// Maximum payload in kg
    pub max_payload_kg: f64,
    
    /// Available electrical power in kW
    pub available_power_kw: f64,
    
    /// Maximum operational altitude in meters
    pub max_altitude_meters: f64,
    
    /// Minimum operational altitude in meters
    pub min_altitude_meters: f64,
    
    /// Maximum range in km
    pub max_range_km: f64,
    
    /// Maximum speed in km/h
    pub max_speed_kmh: f64,
    
    /// Stealth characteristics (0.0 = not stealthy, 1.0 = extremely stealthy)
    pub stealth_factor: f64,
}

impl PlatformTrait for Platform {
    fn name(&self) -> &str {
        match self {
            Platform::Aircraft(aircraft) => aircraft.name(),
            Platform::Ship(ship) => ship.name(),
            Platform::GroundVehicle(vehicle) => vehicle.name(),
            Platform::Drone(drone) => drone.name(),
            Platform::Satellite(satellite) => satellite.name(),
            Platform::FixedSite(site) => site.name(),
            Platform::Personnel(personnel) => personnel.name(),
        }
    }

    fn country(&self) -> &str {
        match self {
            Platform::Aircraft(aircraft) => aircraft.country(),
            Platform::Ship(ship) => ship.country(),
            Platform::GroundVehicle(vehicle) => vehicle.country(),
            Platform::Drone(drone) => drone.country(),
            Platform::Satellite(satellite) => satellite.country(),
            Platform::FixedSite(site) => site.country(),
            Platform::Personnel(personnel) => personnel.country(),
        }
    }

    fn max_payload_kg(&self) -> f64 {
        match self {
            Platform::Aircraft(aircraft) => aircraft.max_payload_kg(),
            Platform::Ship(ship) => ship.max_payload_kg(),
            Platform::GroundVehicle(vehicle) => vehicle.max_payload_kg(),
            Platform::Drone(drone) => drone.max_payload_kg(),
            Platform::Satellite(satellite) => satellite.max_payload_kg(),
            Platform::FixedSite(site) => site.max_payload_kg(),
            Platform::Personnel(personnel) => personnel.max_payload_kg(),
        }
    }

    fn available_power_kw(&self) -> f64 {
        match self {
            Platform::Aircraft(aircraft) => aircraft.available_power_kw(),
            Platform::Ship(ship) => ship.available_power_kw(),
            Platform::GroundVehicle(vehicle) => vehicle.available_power_kw(),
            Platform::Drone(drone) => drone.available_power_kw(),
            Platform::Satellite(satellite) => satellite.available_power_kw(),
            Platform::FixedSite(site) => site.available_power_kw(),
            Platform::Personnel(personnel) => personnel.available_power_kw(),
        }
    }

    fn can_operate_at_altitude(&self, altitude_meters: f64) -> bool {
        match self {
            Platform::Aircraft(aircraft) => aircraft.can_operate_at_altitude(altitude_meters),
            Platform::Ship(ship) => ship.can_operate_at_altitude(altitude_meters),
            Platform::GroundVehicle(vehicle) => vehicle.can_operate_at_altitude(altitude_meters),
            Platform::Drone(drone) => drone.can_operate_at_altitude(altitude_meters),
            Platform::Satellite(satellite) => satellite.can_operate_at_altitude(altitude_meters),
            Platform::FixedSite(site) => site.can_operate_at_altitude(altitude_meters),
            Platform::Personnel(personnel) => personnel.can_operate_at_altitude(altitude_meters),
        }
    }

    fn max_range_km(&self) -> f64 {
        match self {
            Platform::Aircraft(aircraft) => aircraft.max_range_km(),
            Platform::Ship(ship) => ship.max_range_km(),
            Platform::GroundVehicle(vehicle) => vehicle.max_range_km(),
            Platform::Drone(drone) => drone.max_range_km(),
            Platform::Satellite(satellite) => satellite.max_range_km(),
            Platform::FixedSite(site) => site.max_range_km(),
            Platform::Personnel(personnel) => personnel.max_range_km(),
        }
    }

    fn max_speed_kmh(&self) -> f64 {
        match self {
            Platform::Aircraft(aircraft) => aircraft.max_speed_kmh(),
            Platform::Ship(ship) => ship.max_speed_kmh(),
            Platform::GroundVehicle(vehicle) => vehicle.max_speed_kmh(),
            Platform::Drone(drone) => drone.max_speed_kmh(),
            Platform::Satellite(satellite) => satellite.max_speed_kmh(),
            Platform::FixedSite(site) => site.max_speed_kmh(),
            Platform::Personnel(personnel) => personnel.max_speed_kmh(),
        }
    }
}

impl Platform {
    /// Get the name of the platform
    pub fn name(&self) -> &str {
        PlatformTrait::name(self)
    }

    /// Get the country of the platform
    pub fn country(&self) -> &str {
        PlatformTrait::country(self)
    }

    /// Get the max payload of the platform
    pub fn max_payload_kg(&self) -> f64 {
        PlatformTrait::max_payload_kg(self)
    }

    /// Get the available power of the platform
    pub fn available_power_kw(&self) -> f64 {
        PlatformTrait::available_power_kw(self)
    }

    /// Get the max range of the platform
    pub fn max_range_km(&self) -> f64 {
        PlatformTrait::max_range_km(self)
    }

    /// Get the max speed of the platform
    pub fn max_speed_kmh(&self) -> f64 {
        PlatformTrait::max_speed_kmh(self)
    }
}