//! Simulation scenario module
//!
//! Defines scenarios for electronic warfare simulations.

use crate::combat::engagement::Engagement;
use crate::platform::Platform;
use crate::ew::system::EWSystem;
use super::environment::Environment;

/// Event that occurs during a scenario
#[derive(Debug, Clone)]
pub struct ScenarioEvent {
    /// Name of the event
    pub name: String,
    
    /// Description of the event
    pub description: String,
    
    /// Time step at which the event occurs
    pub time_step: u64,
    
    /// Duration of the event in time steps
    pub duration: u64,
    
    /// Whether the event has been processed
    pub processed: bool,
}

/// Scenario for a simulation
#[derive(Debug, Clone)]
pub struct Scenario {
    /// Name of the scenario
    pub name: String,
    
    /// Description of the scenario
    pub description: String,
    
    /// Engagements in the scenario
    pub engagements: Vec<Engagement>,
    
    /// Blue force platforms
    pub blue_platforms: Vec<(Platform, Vec<EWSystem>)>,
    
    /// Red force platforms
    pub red_platforms: Vec<(Platform, Vec<EWSystem>)>,
    
    /// Neutral platforms
    pub neutral_platforms: Vec<(Platform, Vec<EWSystem>)>,
    
    /// Events that occur during the scenario
    pub events: Vec<ScenarioEvent>,
    
    /// Results and metrics from the scenario
    pub results: Vec<String>,
}

impl Scenario {
    /// Create a new scenario
    pub fn new(name: &str, description: &str) -> Self {
        Scenario {
            name: name.to_string(),
            description: description.to_string(),
            engagements: Vec::new(),
            blue_platforms: Vec::new(),
            red_platforms: Vec::new(),
            neutral_platforms: Vec::new(),
            events: Vec::new(),
            results: Vec::new(),
        }
    }
    
    /// Add an engagement to the scenario
    pub fn add_engagement(&mut self, engagement: Engagement) {
        self.engagements.push(engagement);
    }
    
    /// Add a blue force platform with EW systems
    pub fn add_blue_platform(&mut self, platform: Platform, ew_systems: Vec<EWSystem>) {
        self.blue_platforms.push((platform, ew_systems));
    }
    
    /// Add a red force platform with EW systems
    pub fn add_red_platform(&mut self, platform: Platform, ew_systems: Vec<EWSystem>) {
        self.red_platforms.push((platform, ew_systems));
    }
    
    /// Add a neutral platform with EW systems
    pub fn add_neutral_platform(&mut self, platform: Platform, ew_systems: Vec<EWSystem>) {
        self.neutral_platforms.push((platform, ew_systems));
    }
    
    /// Add an event to the scenario
    pub fn add_event(&mut self, event: ScenarioEvent) {
        self.events.push(event);
    }
    
    /// Process events for the current time step
    pub fn process_events(&mut self, time_step: u64) {
        for event in &mut self.events {
            if event.time_step == time_step && !event.processed {
                println!("Event triggered at time step {}: {}", time_step, event.name);
                event.processed = true;
                self.results.push(format!("Event '{}' occurred at time step {}", event.name, time_step));
            }
        }
    }
    
    /// Process a single time step in the simulation
    pub fn process_time_step(&mut self, time_step: u64, environment: &Environment) {
        // Process scheduled events
        self.process_events(time_step);
        
        // Process engagements
        for engagement in &self.engagements {
            let outcome = engagement.simulate();
            self.results.push(format!(
                "Time step {}: Engagement '{}' - Winner: {}, Margin: {:.2}",
                time_step,
                engagement.name,
                outcome.winning_side(),
                outcome.victory_margin()
            ));
        }
        
        // Apply environmental effects
        let propagation_factor = environment.calculate_propagation_factor();
        self.results.push(format!(
            "Time step {}: Environmental propagation factor: {:.2}",
            time_step,
            propagation_factor
        ));
    }
    
    /// Get a summary of the scenario results
    pub fn get_results_summary(&self) -> String {
        if self.results.is_empty() {
            return format!("No results available for scenario '{}'", self.name);
        }
        
        let mut summary = format!("Results for scenario '{}':\n", self.name);
        for (i, result) in self.results.iter().enumerate() {
            summary.push_str(&format!("{}. {}\n", i + 1, result));
        }
        
        summary
    }
} 