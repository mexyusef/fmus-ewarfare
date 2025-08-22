//! Math utility functions
//!
//! Provides mathematical utility functions for various calculations.

/// Calculate the probability of success based on multiple factors
///
/// Takes an array of probability factors (0.0 to 1.0) and combines them
/// to produce an overall probability.
pub fn combine_probabilities(factors: &[f64]) -> f64 {
    if factors.is_empty() {
        return 0.0;
    }
    
    let product: f64 = factors.iter().product();
    product.powf(1.0 / factors.len() as f64)
}

/// Calculate an exponential decay value
///
/// `initial_value` - Starting value
/// `decay_rate` - Rate of decay (higher = faster decay)
/// `time` - Time elapsed
pub fn exponential_decay(initial_value: f64, decay_rate: f64, time: f64) -> f64 {
    initial_value * (-decay_rate * time).exp()
}

/// Calculate signal attenuation over distance
///
/// `power` - Transmitter power in watts
/// `distance` - Distance in meters
/// `frequency` - Frequency in MHz
/// `environmental_factor` - Environmental attenuation factor (1.0 = free space)
pub fn signal_attenuation(power: f64, distance: f64, frequency: f64, environmental_factor: f64) -> f64 {
    if distance <= 0.0 {
        return power;
    }
    
    // Free space path loss formula adjusted with environmental factor
    let wavelength = 299.792458 / frequency; // Speed of light in MHz-m
    let free_space_loss = (4.0 * std::f64::consts::PI * distance / wavelength).powi(2);
    power / (free_space_loss * environmental_factor)
}

/// Calculate radar cross-section factor
///
/// Returns a factor (0.0 to 1.0) representing how visible the object is to radar
/// based on its RCS value in square meters.
pub fn radar_cross_section_factor(rcs_sq_meters: f64) -> f64 {
    // Map RCS to a detection probability factor
    // Typical values: stealth aircraft ~0.0001, fighter ~1, bomber ~10, ship ~1000
    let normalized = (rcs_sq_meters + 0.0001).log10() / 6.0;
    normalized.clamp(0.0, 1.0)
}

/// Calculate the probability of detection based on signal-to-noise ratio
pub fn detection_probability(signal_to_noise_ratio: f64) -> f64 {
    1.0 - (-0.5 * signal_to_noise_ratio).exp()
}

/// Calculate the jamming-to-signal ratio
///
/// `jamming_power` - Jamming power at the target receiver
/// `signal_power` - Signal power at the target receiver
pub fn jamming_to_signal_ratio(jamming_power: f64, signal_power: f64) -> f64 {
    if signal_power <= 0.0 {
        return f64::INFINITY;
    }
    jamming_power / signal_power
}

/// Calculate jamming effectiveness (0.0 to 1.0)
///
/// `j_to_s_ratio` - Jamming-to-signal ratio
pub fn jamming_effectiveness(j_to_s_ratio: f64) -> f64 {
    let normalized = j_to_s_ratio / (j_to_s_ratio + 1.0);
    normalized.clamp(0.0, 1.0)
}

/// Calculate the effective range of a radar
///
/// `power` - Radar power in watts
/// `gain` - Antenna gain
/// `frequency` - Radar frequency in MHz
/// `min_detectable_power` - Minimum detectable power in watts
/// `rcs` - Target radar cross-section in square meters
pub fn radar_range(power: f64, gain: f64, frequency: f64, min_detectable_power: f64, rcs: f64) -> f64 {
    if min_detectable_power <= 0.0 || power <= 0.0 || gain <= 0.0 || rcs <= 0.0 {
        return 0.0;
    }
    
    let wavelength = 299.792458 / frequency; // Speed of light in MHz-m
    let factor = power * gain * gain * wavelength * wavelength * rcs;
    let denominator = (4.0 * std::f64::consts::PI).powi(3) * min_detectable_power;
    
    (factor / denominator).powf(0.25)
} 