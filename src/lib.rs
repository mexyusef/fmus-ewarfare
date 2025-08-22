//! # fmus-ewarfare
//!
//! `fmus-ewarfare` is a comprehensive Rust library for modeling electronic warfare capabilities,
//! tactics, and combat scenarios. This library provides a robust foundation for simulation,
//! analysis, and training in military electronic warfare contexts.
//!
//! ## Features
//!
//! - Electronic warfare system modeling and simulation
//! - Jamming, deception, and electronic protection capabilities
//! - Tactical and combat modeling
//! - Platform integration support
//! - Comprehensive doctrine implementation
//!
//! ## Example
//!
//! ```rust
//! use fmus_ewarfare::ew::system::factories;
//! use fmus_ewarfare::ew::frequency::Frequency;
//!
//! // Create a predefined EW system
//! let jammer = factories::an_alq_99();
//!
//! // Use the jammer to create a jamming effect
//! let effect = jammer.jam("radar", Frequency::from_ghz(10.0), 0.8);
//!
//! println!("Jamming effect: {}", effect);
//! ```

pub mod ew;
pub mod platform;
pub mod combat;
pub mod doctrine;
pub mod simulation;
pub mod interop;
pub mod utils;
pub mod data;

/// Re-export commonly used types for convenience
pub mod prelude {
    pub use crate::ew::system::EWSystem;
    pub use crate::ew::capability::EWCapability;
    pub use crate::ew::frequency::{Frequency, FrequencyRange, FrequencyBand};
    pub use crate::ew::power::{PowerOutput, PowerLevel};
    pub use crate::ew::effect::{Effect, EffectType};
    
    // Capabilities
    pub use crate::ew::capability::jamming::{JammingCapability, JammingTechnique};
    pub use crate::ew::capability::electronic_support::ESCapability;
    
    // Factory functions
    pub use crate::ew::system::factories;
}

// Export version information
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
