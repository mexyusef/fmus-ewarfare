//! Utility module
//!
//! This module provides various utility functions and types for the library.

pub mod math;
pub mod logging;
pub mod units;

/// Generate a universally unique identifier (UUID)
pub fn generate_uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Clamp a value between minimum and maximum values
pub fn clamp<T>(value: T, min: T, max: T) -> T
where
    T: PartialOrd,
{
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// Linear interpolation between two values
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * clamp(t, 0.0, 1.0)
}

/// Calculate the distance between two points in 3D space
pub fn distance_3d(x1: f64, y1: f64, z1: f64, x2: f64, y2: f64, z2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let dz = z2 - z1;
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Calculate the distance between two points in 2D space
pub fn distance_2d(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    (dx * dx + dy * dy).sqrt()
}

/// Convert degrees to radians
pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * std::f64::consts::PI / 180.0
}

/// Convert radians to degrees
pub fn radians_to_degrees(radians: f64) -> f64 {
    radians * 180.0 / std::f64::consts::PI
}

/// Format a number with the specified number of decimal places
pub fn format_number(value: f64, decimal_places: usize) -> String {
    format!("{:.1$}", value, decimal_places)
}

/// Check if a string is a valid identifier
pub fn is_valid_identifier(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    
    let first_char = s.chars().next().unwrap();
    if !first_char.is_alphabetic() && first_char != '_' {
        return false;
    }
    
    s.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// Format a duration in seconds as a human-readable string
pub fn format_duration(seconds: f64) -> String {
    if seconds < 60.0 {
        format!("{:.1} seconds", seconds)
    } else if seconds < 3600.0 {
        let minutes = seconds / 60.0;
        format!("{:.1} minutes", minutes)
    } else if seconds < 86400.0 {
        let hours = seconds / 3600.0;
        format!("{:.1} hours", hours)
    } else {
        let days = seconds / 86400.0;
        format!("{:.1} days", days)
    }
} 