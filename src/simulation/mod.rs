//! Simulation module
//!
//! This module provides types and functionality for simulating electronic warfare
//! scenarios and engagements.

pub mod environment;
pub mod scenario;
pub mod time;
pub mod timeline;
pub mod result;

pub use environment::Environment;
pub use scenario::Scenario;
pub use time::TimeFrame;
pub use timeline::{Timeline, Event, EventType};
pub use result::SimulationResult;

/// Simulation that runs electronic warfare scenarios
#[derive(Debug)]
pub struct Simulation {
    /// Name of the simulation
    pub name: String,

    /// Description of the simulation
    pub description: String,

    /// Scenarios to be simulated
    pub scenarios: Vec<scenario::Scenario>,

    /// Environment settings
    pub environment: environment::Environment,

    /// Simulation time settings
    pub time_frame: time::TimeFrame,

    /// Timeline for event management
    pub timeline: timeline::Timeline,

    /// Whether the simulation is currently running
    pub is_running: bool,

    /// Current time step in the simulation
    pub current_time_step: u64,

    /// Simulation results
    pub results: Option<result::SimulationResult>,
}

impl Simulation {
    /// Create a new simulation
    pub fn new(name: &str, description: &str) -> Self {
        let start_time = chrono::Utc::now();
        let end_time = start_time + chrono::Duration::minutes(30); // Default 30 minutes

        Simulation {
            name: name.to_string(),
            description: description.to_string(),
            scenarios: Vec::new(),
            environment: environment::Environment::default(),
            time_frame: time::TimeFrame::default(),
            timeline: timeline::Timeline::new(start_time, end_time, 1.0), // 1 second steps
            is_running: false,
            current_time_step: 0,
            results: None,
        }
    }
    
    /// Add a scenario to the simulation
    pub fn add_scenario(&mut self, scenario: scenario::Scenario) {
        self.scenarios.push(scenario);
    }
    
    /// Set the environment for the simulation
    pub fn set_environment(&mut self, environment: environment::Environment) {
        self.environment = environment;
    }
    
    /// Set the time frame for the simulation
    pub fn set_time_frame(&mut self, time_frame: time::TimeFrame) {
        self.time_frame = time_frame;
    }
    
    /// Start the simulation
    pub fn start(&mut self) {
        self.is_running = true;
        self.current_time_step = 0;
        println!("Starting simulation: {}", self.name);
    }
    
    /// Stop the simulation
    pub fn stop(&mut self) {
        self.is_running = false;
        println!("Simulation stopped at time step {}", self.current_time_step);
    }
    
    /// Step the simulation forward by one time step
    pub fn step(&mut self) {
        if !self.is_running {
            return;
        }
        
        self.current_time_step += 1;
        
        // Process each scenario at the current time step
        for scenario in &mut self.scenarios {
            scenario.process_time_step(self.current_time_step, &self.environment);
        }
        
        // Check if we've reached the end of the simulation
        if self.current_time_step >= self.time_frame.total_steps() {
            self.stop();
        }
    }
    
    /// Run the simulation to completion
    pub fn run_to_completion(&mut self) {
        self.start();
        
        while self.is_running {
            self.step();
        }
        
        println!("Simulation {} completed after {} time steps", self.name, self.current_time_step);
    }
} 