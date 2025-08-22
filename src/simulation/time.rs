//! Simulation time module
//!
//! Defines time-related functionality for simulations.

/// Time units for simulation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeUnit {
    /// Milliseconds
    Millisecond,
    
    /// Seconds
    Second,
    
    /// Minutes
    Minute,
    
    /// Hours
    Hour,
    
    /// Days
    Day,
}

/// Time frame for a simulation
#[derive(Debug, Clone)]
pub struct TimeFrame {
    /// Start time in seconds
    pub start_time: f64,
    
    /// End time in seconds
    pub end_time: f64,
    
    /// Time step size in seconds
    pub step_size: f64,
    
    /// Time unit for display
    pub display_unit: TimeUnit,
}

impl Default for TimeFrame {
    fn default() -> Self {
        TimeFrame {
            start_time: 0.0,
            end_time: 300.0,  // 5 minutes by default
            step_size: 1.0,   // 1 second by default
            display_unit: TimeUnit::Second,
        }
    }
}

impl TimeFrame {
    /// Create a new time frame
    pub fn new(start_time: f64, end_time: f64, step_size: f64) -> Self {
        TimeFrame {
            start_time,
            end_time,
            step_size,
            display_unit: TimeUnit::Second,
        }
    }
    
    /// Set the display unit
    pub fn with_display_unit(mut self, unit: TimeUnit) -> Self {
        self.display_unit = unit;
        self
    }
    
    /// Calculate the total number of time steps
    pub fn total_steps(&self) -> u64 {
        if self.step_size <= 0.0 {
            return 0;
        }
        
        ((self.end_time - self.start_time) / self.step_size).ceil() as u64
    }
    
    /// Convert a time step to the actual simulation time in seconds
    pub fn time_at_step(&self, step: u64) -> f64 {
        self.start_time + (step as f64 * self.step_size)
    }
    
    /// Convert actual simulation time to the nearest time step
    pub fn step_at_time(&self, time: f64) -> u64 {
        if time <= self.start_time {
            return 0;
        }
        
        if time >= self.end_time {
            return self.total_steps();
        }
        
        ((time - self.start_time) / self.step_size).round() as u64
    }
    
    /// Format a time value according to the display unit
    pub fn format_time(&self, time_seconds: f64) -> String {
        match self.display_unit {
            TimeUnit::Millisecond => format!("{:.0} ms", time_seconds * 1000.0),
            TimeUnit::Second => format!("{:.1} s", time_seconds),
            TimeUnit::Minute => format!("{:.2} min", time_seconds / 60.0),
            TimeUnit::Hour => format!("{:.3} h", time_seconds / 3600.0),
            TimeUnit::Day => format!("{:.4} d", time_seconds / 86400.0),
        }
    }
    
    /// Check if a given time is within the time frame
    pub fn contains_time(&self, time: f64) -> bool {
        time >= self.start_time && time <= self.end_time
    }
    
    /// Get the duration of the time frame in seconds
    pub fn duration_seconds(&self) -> f64 {
        self.end_time - self.start_time
    }
} 