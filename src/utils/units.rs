//! Unit conversion utilities
//!
//! Provides functions for converting between different units of measurement.

/// Convert kilometers to miles
pub fn km_to_miles(kilometers: f64) -> f64 {
    kilometers * 0.621371
}

/// Convert miles to kilometers
pub fn miles_to_km(miles: f64) -> f64 {
    miles * 1.60934
}

/// Convert meters to feet
pub fn meters_to_feet(meters: f64) -> f64 {
    meters * 3.28084
}

/// Convert feet to meters
pub fn feet_to_meters(feet: f64) -> f64 {
    feet * 0.3048
}

/// Convert kilometers per hour to meters per second
pub fn kmh_to_mps(kmh: f64) -> f64 {
    kmh / 3.6
}

/// Convert meters per second to kilometers per hour
pub fn mps_to_kmh(mps: f64) -> f64 {
    mps * 3.6
}

/// Convert kilometers per hour to knots
pub fn kmh_to_knots(kmh: f64) -> f64 {
    kmh * 0.539957
}

/// Convert knots to kilometers per hour
pub fn knots_to_kmh(knots: f64) -> f64 {
    knots * 1.852
}

/// Convert degrees Celsius to degrees Fahrenheit
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0/5.0 + 32.0
}

/// Convert degrees Fahrenheit to degrees Celsius
pub fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0/9.0
}

/// Convert degrees to grads
pub fn degrees_to_grads(degrees: f64) -> f64 {
    degrees * 10.0/9.0
}

/// Convert grads to degrees
pub fn grads_to_degrees(grads: f64) -> f64 {
    grads * 9.0/10.0
}

/// Convert kilowatts to decibel-watts (dBW)
pub fn kw_to_dbw(kilowatts: f64) -> f64 {
    10.0 * (kilowatts * 1000.0).log10()
}

/// Convert decibel-watts (dBW) to kilowatts
pub fn dbw_to_kw(dbw: f64) -> f64 {
    10.0_f64.powf(dbw / 10.0) / 1000.0
}

/// Convert watts to decibel-milliwatts (dBm)
pub fn watts_to_dbm(watts: f64) -> f64 {
    10.0 * (watts * 1000.0).log10()
}

/// Convert decibel-milliwatts (dBm) to watts
pub fn dbm_to_watts(dbm: f64) -> f64 {
    10.0_f64.powf(dbm / 10.0) / 1000.0
}

/// Convert MHz to wavelength in meters
pub fn mhz_to_wavelength_m(mhz: f64) -> f64 {
    299.792458 / mhz
}

/// Convert wavelength in meters to MHz
pub fn wavelength_m_to_mhz(wavelength_m: f64) -> f64 {
    299.792458 / wavelength_m
}

/// Convert GHz to wavelength in cm
pub fn ghz_to_wavelength_cm(ghz: f64) -> f64 {
    29.9792458 / ghz
}

/// Convert wavelength in cm to GHz
pub fn wavelength_cm_to_ghz(wavelength_cm: f64) -> f64 {
    29.9792458 / wavelength_cm
} 