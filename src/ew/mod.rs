//! Electronic Warfare module
//!
//! This module provides types and functionality for modeling electronic warfare systems,
//! capabilities, and effects.

pub mod capability;
pub mod system;
pub mod frequency;
pub mod power;
pub mod effect;

pub use system::EWSystem;
pub use frequency::{Frequency, FrequencyRange, FrequencyBand};
pub use power::{PowerOutput, PowerLevel};
pub use effect::Effect;

/// Common types for electronic warfare systems
pub mod types {
    pub use super::frequency::{Frequency, FrequencyRange, FrequencyBand};
    pub use super::power::{PowerOutput, PowerLevel};
    pub use super::system::EWSystem;
    pub use super::capability::EWCapability;
} 