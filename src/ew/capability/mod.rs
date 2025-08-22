//! Electronic Warfare Capabilities module
//!
//! This module defines different types of electronic warfare capabilities
//! such as jamming, deception, and electronic support.

pub mod jamming;
pub mod deception;
pub mod sigint;
pub mod anti_radiation;
pub mod electronic_support;
pub mod electronic_protection;

pub use jamming::{JammingCapability, JammingTechnique, NoiseJammingTechnique, DeceptiveJammingTechnique};
pub use deception::{DeceptionCapability, DeceptionType};
pub use sigint::{SIGINTCapability, SIGINTType};
pub use anti_radiation::AntiRadiationCapability;
pub use electronic_support::ESCapability;
pub use electronic_protection::EPCapability;

/// Enum representing different types of electronic warfare capabilities
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum EWCapability {
    /// Jamming capability for disrupting enemy communications and radar
    Jamming(JammingCapability),
    
    /// Deception capability for misleading enemy sensors
    Deception(DeceptionCapability),
    
    /// Anti-radiation capability for targeting enemy emitters
    AntiRadiation(AntiRadiationCapability),
    
    /// Signal intelligence capability for gathering intelligence
    SignalIntelligence(SIGINTCapability),
    
    /// Electronic support capability for detecting and analyzing signals
    ElectronicSupport(ESCapability),
    
    /// Electronic protection capability for defending against EW attacks
    ElectronicProtection(EPCapability),
} 