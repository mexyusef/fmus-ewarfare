//! Force composition module for combat scenarios
//!
//! This module provides types and functionality for modeling military force
//! composition and organization.

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use crate::platform::Platform;
use crate::ew::system::EWSystem;
use super::mission::{Side, ForceCapabilities};

/// Represents the composition and organization of a military force
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForceComposition {
    /// Name of the force composition
    pub name: String,
    
    /// Description of the force
    pub description: String,
    
    /// Side this force belongs to
    pub side: Side,
    
    /// Units that make up this force
    pub units: Vec<Unit>,
    
    /// Overall force capabilities
    pub capabilities: ForceCapabilities,
    
    /// Command structure
    pub command_structure: CommandStructure,
    
    /// Force readiness level (0.0 to 1.0)
    pub readiness_level: f64,
    
    /// Morale level (0.0 to 1.0)
    pub morale_level: f64,
}

/// A military unit within a force
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Unit {
    /// Name of the unit
    pub name: String,
    
    /// Type of unit
    pub unit_type: UnitType,
    
    /// Platforms assigned to this unit
    pub platforms: Vec<Platform>,
    
    /// EW systems assigned to this unit
    pub ew_systems: Vec<EWSystem>,
    
    /// Unit capabilities
    pub capabilities: UnitCapabilities,
    
    /// Current status of the unit
    pub status: UnitStatus,
    
    /// Position in the command hierarchy
    pub command_level: CommandLevel,
}

/// Types of military units
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnitType {
    /// Fighter squadron
    FighterSquadron,
    
    /// Attack squadron
    AttackSquadron,
    
    /// Electronic warfare squadron
    EWSquadron,
    
    /// Air defense unit
    AirDefense,
    
    /// Naval task force
    NavalTaskForce,
    
    /// Ground force unit
    GroundForce,
    
    /// Special operations unit
    SpecialOperations,
    
    /// Support unit
    Support,
    
    /// Command and control unit
    CommandControl,
    
    /// Intelligence unit
    Intelligence,
}

/// Capabilities of a military unit
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UnitCapabilities {
    /// Combat effectiveness (0.0 to 1.0)
    pub combat_effectiveness: f64,
    
    /// Electronic warfare capability (0.0 to 1.0)
    pub ew_capability: f64,
    
    /// Mobility (0.0 to 1.0)
    pub mobility: f64,
    
    /// Survivability (0.0 to 1.0)
    pub survivability: f64,
    
    /// Communication capability (0.0 to 1.0)
    pub communication: f64,
    
    /// Logistics capability (0.0 to 1.0)
    pub logistics: f64,
}

/// Status of a military unit
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnitStatus {
    /// Unit is fully operational
    Operational,
    
    /// Unit is partially operational
    PartiallyOperational,
    
    /// Unit is non-operational
    NonOperational,
    
    /// Unit is in reserve
    Reserve,
    
    /// Unit is being resupplied
    Resupplying,
    
    /// Unit is under repair
    UnderRepair,
    
    /// Unit is destroyed
    Destroyed,
}

/// Command level in the military hierarchy
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CommandLevel {
    /// Strategic level
    Strategic,
    
    /// Operational level
    Operational,
    
    /// Tactical level
    Tactical,
    
    /// Unit level
    Unit,
    
    /// Individual platform level
    Platform,
}

/// Command structure for a force
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandStructure {
    /// Commander information
    pub commander: Commander,
    
    /// Command relationships between units
    pub command_relationships: HashMap<String, Vec<String>>,
    
    /// Communication links between units
    pub communication_links: Vec<CommunicationLink>,
    
    /// Decision-making authority levels
    pub authority_levels: HashMap<CommandLevel, Vec<String>>,
}

/// Information about a military commander
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Commander {
    /// Name or designation of the commander
    pub name: String,
    
    /// Command level
    pub level: CommandLevel,
    
    /// Experience level (0.0 to 1.0)
    pub experience: f64,
    
    /// Leadership effectiveness (0.0 to 1.0)
    pub leadership: f64,
    
    /// Decision-making speed (0.0 to 1.0)
    pub decision_speed: f64,
}

/// Communication link between units
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunicationLink {
    /// Source unit
    pub from_unit: String,
    
    /// Destination unit
    pub to_unit: String,
    
    /// Type of communication link
    pub link_type: CommunicationLinkType,
    
    /// Reliability of the link (0.0 to 1.0)
    pub reliability: f64,
    
    /// Bandwidth or capacity
    pub capacity: f64,
    
    /// Whether the link is currently active
    pub active: bool,
}

/// Types of communication links
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommunicationLinkType {
    /// Radio communication
    Radio,
    
    /// Satellite communication
    Satellite,
    
    /// Data link
    DataLink,
    
    /// Secure communication
    Secure,
    
    /// Tactical data link
    TacticalDataLink,
    
    /// Visual signals
    Visual,
    
    /// Hardwired connection
    Hardwired,
}

impl ForceComposition {
    /// Create a new force composition
    pub fn new(name: impl Into<String>, side: Side) -> Self {
        ForceComposition {
            name: name.into(),
            description: String::new(),
            side,
            units: Vec::new(),
            capabilities: ForceCapabilities::default(),
            command_structure: CommandStructure::default(),
            readiness_level: 1.0,
            morale_level: 1.0,
        }
    }
    
    /// Add a unit to the force
    pub fn add_unit(&mut self, unit: Unit) {
        self.units.push(unit);
        self.recalculate_capabilities();
    }
    
    /// Get all platforms in the force
    pub fn all_platforms(&self) -> Vec<&Platform> {
        self.units.iter()
            .flat_map(|unit| &unit.platforms)
            .collect()
    }
    
    /// Get all EW systems in the force
    pub fn all_ew_systems(&self) -> Vec<&EWSystem> {
        self.units.iter()
            .flat_map(|unit| &unit.ew_systems)
            .collect()
    }
    
    /// Get operational units
    pub fn operational_units(&self) -> Vec<&Unit> {
        self.units.iter()
            .filter(|unit| matches!(unit.status, UnitStatus::Operational | UnitStatus::PartiallyOperational))
            .collect()
    }
    
    /// Calculate overall force effectiveness
    pub fn overall_effectiveness(&self) -> f64 {
        if self.units.is_empty() {
            return 0.0;
        }
        
        let operational_units = self.operational_units();
        if operational_units.is_empty() {
            return 0.0;
        }
        
        let avg_unit_effectiveness: f64 = operational_units.iter()
            .map(|unit| unit.capabilities.combat_effectiveness)
            .sum::<f64>() / operational_units.len() as f64;
        
        // Factor in readiness and morale
        avg_unit_effectiveness * self.readiness_level * self.morale_level
    }
    
    /// Recalculate force capabilities based on constituent units
    fn recalculate_capabilities(&mut self) {
        if self.units.is_empty() {
            self.capabilities = ForceCapabilities::default();
            return;
        }

        // Collect operational units data to avoid borrowing issues
        let operational_data: Vec<_> = self.units.iter()
            .filter(|unit| matches!(unit.status, UnitStatus::Operational | UnitStatus::PartiallyOperational))
            .map(|unit| (
                unit.capabilities.combat_effectiveness,
                unit.capabilities.ew_capability,
                unit.capabilities.communication,
                unit.capabilities.logistics,
                matches!(unit.unit_type, UnitType::Intelligence)
            ))
            .collect();

        if operational_data.is_empty() {
            self.capabilities = ForceCapabilities::default();
            return;
        }

        let count = operational_data.len() as f64;

        self.capabilities.air_superiority = operational_data.iter()
            .map(|(combat_eff, _, _, _, _)| combat_eff)
            .sum::<f64>() / count;

        self.capabilities.electronic_warfare = operational_data.iter()
            .map(|(_, ew_cap, _, _, _)| ew_cap)
            .sum::<f64>() / count;

        self.capabilities.intelligence = operational_data.iter()
            .filter(|(_, _, _, _, is_intel)| *is_intel)
            .map(|(combat_eff, _, _, _, _)| combat_eff)
            .sum::<f64>() / count.max(1.0);

        self.capabilities.command_control = operational_data.iter()
            .map(|(_, _, comm, _, _)| comm)
            .sum::<f64>() / count;

        self.capabilities.logistics = operational_data.iter()
            .map(|(_, _, _, logistics, _)| logistics)
            .sum::<f64>() / count;
    }
}

impl Default for CommandStructure {
    fn default() -> Self {
        CommandStructure {
            commander: Commander {
                name: "Unknown".to_string(),
                level: CommandLevel::Tactical,
                experience: 0.5,
                leadership: 0.5,
                decision_speed: 0.5,
            },
            command_relationships: HashMap::new(),
            communication_links: Vec::new(),
            authority_levels: HashMap::new(),
        }
    }
}
