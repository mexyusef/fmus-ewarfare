//! Electronic Warfare System module
//!
//! This module provides the core representation of electronic warfare systems,
//! their capabilities, and interfaces for using them.

use crate::ew::capability::EWCapability;
use crate::ew::frequency::{Frequency, FrequencyRange};
use crate::ew::power::{PowerOutput, PowerLevel};
use crate::ew::effect::{Effect, EffectType};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Represents an electronic warfare system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EWSystem {
    /// Name of the EW system
    pub name: String,
    
    /// Description of the EW system
    pub description: String,

    /// Type of EW system (jammer, detector, etc.)
    pub system_type: String,

    /// Capabilities of the EW system
    pub capabilities: Vec<EWCapability>,

    /// Power output specifications
    pub power_output: PowerOutput,

    /// Power outputs available (for compatibility)
    pub power_outputs: Vec<PowerOutput>,

    /// Operational frequency ranges
    pub frequency_ranges: Vec<FrequencyRange>,

    /// Available power levels
    pub power_levels: Vec<PowerLevel>,

    /// Platform this system is installed on (if any)
    pub platform: Option<String>,

    /// Compatible platforms (for compatibility)
    pub compatible_platforms: Vec<String>,

    /// Additional specifications and characteristics
    pub specifications: HashMap<String, String>,
}

impl EWSystem {
    /// Create a new EW system with the given name
    pub fn new(name: impl Into<String>) -> EWSystemBuilder {
        EWSystemBuilder::new(name)
    }
    
    /// Check if this system can operate in the given frequency
    pub fn can_operate_at(&self, frequency: &Frequency) -> bool {
        self.frequency_ranges.iter().any(|range| range.contains(frequency))
    }
    
    /// Get all capabilities of a specific type
    pub fn capabilities_of_type(&self, capability_type: &str) -> Vec<&EWCapability> {
        self.capabilities.iter()
            .filter(|capability| match capability {
                EWCapability::Jamming(_) => capability_type == "jamming",
                EWCapability::Deception(_) => capability_type == "deception",
                EWCapability::AntiRadiation(_) => capability_type == "anti_radiation",
                EWCapability::SignalIntelligence(_) => capability_type == "sigint",
                EWCapability::ElectronicSupport(_) => capability_type == "electronic_support",
                EWCapability::ElectronicProtection(_) => capability_type == "electronic_protection",
            })
            .collect()
    }
    
    /// Get the maximum power level available
    pub fn max_power_level(&self) -> Option<&PowerLevel> {
        self.power_levels.iter()
            .max_by(|a, b| a.output.watts().partial_cmp(&b.output.watts()).unwrap())
    }
    
    /// Get the minimum power level available
    pub fn min_power_level(&self) -> Option<&PowerLevel> {
        self.power_levels.iter()
            .min_by(|a, b| a.output.watts().partial_cmp(&b.output.watts()).unwrap())
    }
    
    /// Get the power level closest to the requested power
    pub fn closest_power_level(&self, requested_power: PowerOutput) -> Option<&PowerLevel> {
        self.power_levels.iter()
            .min_by(|a, b| {
                let a_diff = (a.output.watts() - requested_power.watts()).abs();
                let b_diff = (b.output.watts() - requested_power.watts()).abs();
                a_diff.partial_cmp(&b_diff).unwrap()
            })
    }
    
    /// Create a jamming effect against a target
    pub fn jam(&self, target_type: &str, frequency: Frequency, power_allocation: f64) -> Effect {
        let effect_type = match target_type {
            "radar" => EffectType::RadarJamming,
            "communications" => EffectType::CommunicationsJamming,
            "navigation" => EffectType::NavigationJamming,
            _ => EffectType::ElectronicDisruption,
        };
        
        // Calculate base effectiveness
        let can_operate = self.can_operate_at(&frequency);
        if !can_operate {
            return Effect::new(
                effect_type,
                0.0,
                Some(0.0),
                format!("Frequency {} outside operational range", frequency),
            );
        }
        
        // Calculate effectiveness based on power, capability, etc.
        let jamming_capabilities = self.capabilities_of_type("jamming");
        let has_jamming = !jamming_capabilities.is_empty();
        
        if !has_jamming {
            return Effect::new(
                effect_type,
                0.0,
                Some(0.0),
                "System lacks jamming capability",
            );
        }
        
        // Simple effectiveness model based on power allocation
        let effectiveness = power_allocation.min(1.0).max(0.0) * 0.9;
        
        Effect::new(
            effect_type,
            effectiveness,
            None, // Continues until jammer stops
            format!("Jamming {} at {}", target_type, frequency),
        )
    }
}

/// Builder for EW systems
pub struct EWSystemBuilder {
    name: String,
    description: String,
    system_type: String,
    capabilities: Vec<EWCapability>,
    power_output: PowerOutput,
    power_outputs: Vec<PowerOutput>,
    frequency_ranges: Vec<FrequencyRange>,
    power_levels: Vec<PowerLevel>,
    platform: Option<String>,
    compatible_platforms: Vec<String>,
    specifications: HashMap<String, String>,
}

impl EWSystemBuilder {
    /// Create a new EW system builder
    pub fn new(name: impl Into<String>) -> Self {
        EWSystemBuilder {
            name: name.into(),
            description: String::new(),
            system_type: "Generic".to_string(),
            capabilities: Vec::new(),
            power_output: PowerOutput::new(0.0),
            power_outputs: Vec::new(),
            frequency_ranges: Vec::new(),
            power_levels: Vec::new(),
            platform: None,
            compatible_platforms: Vec::new(),
            specifications: HashMap::new(),
        }
    }
    
    /// Set the description of the EW system
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }
    
    /// Add a capability to the EW system
    pub fn with_capability(mut self, capability: EWCapability) -> Self {
        self.capabilities.push(capability);
        self
    }
    
    /// Set the power output of the EW system
    pub fn with_power(mut self, power: PowerOutput) -> Self {
        self.power_output = power;
        // Generate standard power levels if none exist yet
        if self.power_levels.is_empty() {
            self.power_levels = PowerLevel::standard_levels(power);
        }
        self
    }
    
    /// Add a frequency range to the EW system
    pub fn with_frequency_range(mut self, range: FrequencyRange) -> Self {
        self.frequency_ranges.push(range);
        self
    }
    
    /// Add a power level to the EW system
    pub fn with_power_level(mut self, level: PowerLevel) -> Self {
        self.power_levels.push(level);
        self
    }
    
    /// Set the platform this system is installed on
    pub fn with_platform(mut self, platform: impl Into<String>) -> Self {
        self.platform = Some(platform.into());
        self
    }
    
    /// Add a specification to the EW system
    pub fn with_specification(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.specifications.insert(key.into(), value.into());
        self
    }
    
    /// Build the EW system
    pub fn build(self) -> EWSystem {
        let mut power_outputs = self.power_outputs;
        if power_outputs.is_empty() {
            power_outputs.push(self.power_output.clone());
        }

        EWSystem {
            name: self.name,
            description: self.description,
            system_type: self.system_type,
            capabilities: self.capabilities,
            power_output: self.power_output,
            power_outputs,
            frequency_ranges: self.frequency_ranges,
            power_levels: self.power_levels,
            platform: self.platform,
            compatible_platforms: self.compatible_platforms,
            specifications: self.specifications,
        }
    }
}

/// Factory functions for common EW systems
pub mod factories {
    use super::*;
    use crate::ew::capability::{
        JammingCapability, JammingTechnique, NoiseJammingTechnique, DeceptiveJammingTechnique
    };
    use crate::ew::frequency::FrequencyBand;
    
    /// Create AN/ALQ-99 tactical jamming system
    pub fn an_alq_99() -> EWSystem {
        let jamming_capability = EWCapability::Jamming(
            JammingCapability {
                jamming_techniques: vec![
                    JammingTechnique::NoiseJamming(NoiseJammingTechnique::Broadband),
                    JammingTechnique::NoiseJamming(NoiseJammingTechnique::Narrowband),
                    JammingTechnique::DeceptiveJamming(DeceptiveJammingTechnique::RangeDeception),
                ],
                effective_range: 400.0, // km
                power_levels: vec![],    // Will be populated from system power
                frequency_ranges: vec![],  // Will be added at the system level
            }
        );
        
        EWSystem::new("AN/ALQ-99")
            .with_description("Tactical Jamming System used on EA-18G Growler")
            .with_capability(jamming_capability)
            .with_power(PowerOutput::from_kilowatts(6.5))
            .with_frequency_range(FrequencyRange::new(
                Frequency::new(500.0),  // 500 MHz
                Frequency::from_ghz(18.0),
            ))
            .with_platform("EA-18G Growler")
            .with_specification("Weight", "680 kg")
            .with_specification("Pods", "Up to 5")
            .build()
    }
    
    /// Create a Khibiny EW system (used on Su-35)
    pub fn khibiny() -> EWSystem {
        let jamming_capability = EWCapability::Jamming(
            JammingCapability {
                jamming_techniques: vec![
                    JammingTechnique::NoiseJamming(NoiseJammingTechnique::Narrowband),
                    JammingTechnique::DeceptiveJamming(DeceptiveJammingTechnique::FalseTarget),
                ],
                effective_range: 300.0, // km
                power_levels: vec![],    // Will be populated from system power
                frequency_ranges: vec![],  // Will be added at the system level
            }
        );
        
        EWSystem::new("Khibiny")
            .with_description("Russian airborne EW complex for Su-35 and Su-30SM aircraft")
            .with_capability(jamming_capability)
            .with_power(PowerOutput::from_kilowatts(4.0))
            .with_frequency_range(FrequencyRange::new(
                Frequency::new(100.0),  // 100 MHz
                Frequency::from_ghz(10.0),
            ))
            .with_platform("Su-35")
            .with_specification("Type", "Wingtip pods")
            .build()
    }

    /// Create a generic electronic support system
    pub fn electronic_support_system() -> EWSystem {
        let es_capability = EWCapability::ElectronicSupport(
            crate::ew::capability::electronic_support::ESCapability::new()
                .with_detection_range(200.0)
                .with_monitored_frequency_range(FrequencyRange::new(
                    Frequency::from_ghz(1.0),
                    Frequency::from_ghz(18.0)
                ))
        );

        EWSystemBuilder::new("Generic ES System")
            .with_description("Electronic support and surveillance system")
            .with_capability(es_capability)
            .with_power(PowerOutput::from_kilowatts(50.0))
            .with_frequency_range(FrequencyRange::new(
                Frequency::from_ghz(1.0),
                Frequency::from_ghz(18.0)
            ))
            .build()
    }

    /// Create a search radar system
    pub fn search_radar() -> EWSystem {
        EWSystemBuilder::new("Search Radar")
            .with_description("Long-range surveillance radar")
            .with_power(PowerOutput::from_kilowatts(1000.0))
            .with_frequency_range(FrequencyRange::new(
                Frequency::from_ghz(2.0),
                Frequency::from_ghz(4.0)
            ))
            .build()
    }

    /// Create a defensive jammer system
    pub fn defensive_jammer() -> EWSystem {
        let jamming_capability = EWCapability::Jamming(
            JammingCapability {
                jamming_techniques: vec![
                    JammingTechnique::NoiseJamming(NoiseJammingTechnique::Broadband),
                    JammingTechnique::BarrageJamming,
                ],
                effective_range: 100.0,
                power_levels: vec![],
                frequency_ranges: vec![],
            }
        );

        EWSystemBuilder::new("Defensive Jammer")
            .with_description("Short-range defensive jamming system")
            .with_capability(jamming_capability)
            .with_power(PowerOutput::from_kilowatts(200.0))
            .with_frequency_range(FrequencyRange::new(
                Frequency::from_ghz(8.0),
                Frequency::from_ghz(12.0)
            ))
            .build()
    }
}