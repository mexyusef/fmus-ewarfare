//! Mission module for combat scenarios
//!
//! This module provides types and functionality for modeling military missions
//! involving electronic warfare systems.

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use crate::platform::Platform;
use crate::ew::system::EWSystem;
use super::engagement::Engagement;
use super::outcome::CombatOutcome;

/// Represents a military mission involving electronic warfare
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mission {
    /// Name of the mission
    pub name: String,
    
    /// Description of the mission
    pub description: String,
    
    /// Type of mission
    pub mission_type: MissionType,
    
    /// Mission objectives
    pub objectives: Vec<Objective>,
    
    /// Forces participating in the mission
    pub forces: Vec<Force>,
    
    /// Environment conditions for the mission
    pub environment: Environment,
    
    /// Mission duration in seconds
    pub duration_seconds: f64,
    
    /// Mission status
    pub status: MissionStatus,
    
    /// Mission results (populated after execution)
    pub results: Option<MissionResult>,
}

/// Types of military missions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionType {
    /// Suppression of Enemy Air Defenses
    SEAD,
    
    /// Beyond Visual Range combat
    BVR,
    
    /// Close air combat (dogfight)
    Dogfight,
    
    /// Swarm operation
    SwarmOperation,
    
    /// Ship-air coordination
    ShipAirCoordination,
    
    /// Urban tank combat
    UrbanTankCombat,
    
    /// Multi-domain operation
    MultiDomainOperation,
    
    /// Electronic warfare support
    EWSupport,
    
    /// Intelligence gathering
    Intelligence,
    
    /// Training exercise
    Training,
}

/// Mission objective
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Objective {
    /// Name of the objective
    pub name: String,
    
    /// Description of the objective
    pub description: String,
    
    /// Type of objective
    pub objective_type: ObjectiveType,
    
    /// Priority level (1-10, where 10 is highest)
    pub priority: u8,
    
    /// Success criteria
    pub success_criteria: Vec<SuccessCriterion>,
    
    /// Whether this objective has been completed
    pub completed: bool,
    
    /// Completion percentage (0.0 to 1.0)
    pub completion_percentage: f64,
}

/// Types of mission objectives
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectiveType {
    /// Destroy a specific target
    Destroy,
    
    /// Suppress enemy capabilities
    Suppress,
    
    /// Protect friendly assets
    Protect,
    
    /// Gather intelligence
    Intelligence,
    
    /// Establish control
    Control,
    
    /// Disrupt enemy operations
    Disrupt,
    
    /// Escort friendly forces
    Escort,
    
    /// Reconnaissance
    Reconnaissance,
}

/// Success criterion for an objective
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuccessCriterion {
    /// Description of the criterion
    pub description: String,
    
    /// Metric to measure
    pub metric: String,
    
    /// Target value for success
    pub target_value: f64,
    
    /// Current value
    pub current_value: f64,
    
    /// Whether this criterion has been met
    pub met: bool,
}

/// Military force participating in a mission
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Force {
    /// Name of the force
    pub name: String,
    
    /// Side (friendly, hostile, neutral)
    pub side: Side,
    
    /// Platforms in this force
    pub platforms: Vec<Platform>,
    
    /// EW systems available to this force
    pub ew_systems: Vec<EWSystem>,
    
    /// Force capabilities
    pub capabilities: ForceCapabilities,
}

/// Side designation for forces
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    /// Friendly forces
    Friendly,
    
    /// Hostile forces
    Hostile,
    
    /// Neutral forces
    Neutral,
    
    /// Unknown forces
    Unknown,
}

/// Capabilities of a military force
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ForceCapabilities {
    /// Air superiority capability (0.0 to 1.0)
    pub air_superiority: f64,
    
    /// Electronic warfare capability (0.0 to 1.0)
    pub electronic_warfare: f64,
    
    /// Intelligence gathering capability (0.0 to 1.0)
    pub intelligence: f64,
    
    /// Command and control capability (0.0 to 1.0)
    pub command_control: f64,
    
    /// Logistics capability (0.0 to 1.0)
    pub logistics: f64,
}

/// Environmental conditions for a mission
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Environment {
    /// Weather conditions
    pub weather: Weather,
    
    /// Time of day
    pub time_of_day: TimeOfDay,
    
    /// Terrain type
    pub terrain: TerrainType,
    
    /// Visibility in kilometers
    pub visibility_km: f64,
    
    /// Electronic environment factors
    pub electronic_environment: ElectronicEnvironment,
}

/// Weather conditions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Weather {
    /// Clear skies
    Clear,
    
    /// Partly cloudy
    PartlyCloudy,
    
    /// Overcast
    Overcast,
    
    /// Rain
    Rain,
    
    /// Snow
    Snow,
    
    /// Fog
    Fog,
    
    /// Storm
    Storm,
}

/// Time of day
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeOfDay {
    /// Dawn
    Dawn,
    
    /// Day
    Day,
    
    /// Dusk
    Dusk,
    
    /// Night
    Night,
}

/// Terrain type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TerrainType {
    /// Open terrain
    Open,
    
    /// Urban
    Urban,
    
    /// Forest
    Forest,
    
    /// Mountain
    Mountain,
    
    /// Desert
    Desert,
    
    /// Coastal
    Coastal,
    
    /// Maritime
    Maritime,
}

/// Electronic environment factors
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ElectronicEnvironment {
    /// Background noise level (0.0 to 1.0)
    pub noise_level: f64,
    
    /// Interference level (0.0 to 1.0)
    pub interference_level: f64,
    
    /// Atmospheric conditions affecting RF propagation
    pub atmospheric_conditions: f64,
}

/// Mission execution status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionStatus {
    /// Mission is being planned
    Planning,
    
    /// Mission is ready to execute
    Ready,
    
    /// Mission is currently executing
    Executing,
    
    /// Mission completed successfully
    Completed,
    
    /// Mission failed
    Failed,
    
    /// Mission was aborted
    Aborted,
}

/// Results of a completed mission
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionResult {
    /// Overall mission success (0.0 to 1.0)
    pub success_rate: f64,
    
    /// Objectives completion status
    pub objectives_completed: usize,
    
    /// Total objectives
    pub total_objectives: usize,
    
    /// Individual engagement outcomes
    pub engagement_outcomes: Vec<CombatOutcome>,
    
    /// Mission duration in seconds
    pub actual_duration_seconds: f64,
    
    /// Casualties and losses
    pub casualties: HashMap<Side, CasualtyReport>,
    
    /// Lessons learned and notes
    pub notes: Vec<String>,
}

/// Casualty and loss report
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CasualtyReport {
    /// Platforms lost
    pub platforms_lost: usize,
    
    /// Platforms damaged
    pub platforms_damaged: usize,
    
    /// EW systems destroyed
    pub ew_systems_destroyed: usize,
    
    /// EW systems damaged
    pub ew_systems_damaged: usize,
}

impl Default for Weather {
    fn default() -> Self {
        Weather::Clear
    }
}

impl Default for TimeOfDay {
    fn default() -> Self {
        TimeOfDay::Day
    }
}

impl Default for TerrainType {
    fn default() -> Self {
        TerrainType::Open
    }
}
