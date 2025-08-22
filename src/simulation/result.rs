//! Simulation result module
//!
//! This module provides types and functionality for analyzing and reporting
//! simulation results.

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc, Duration};
use crate::ew::effect::{Effect, EffectType};
use crate::combat::mission::{Mission, MissionResult, Side};
use crate::combat::outcome::CombatOutcome;
use super::timeline::{Event, EventResult};

/// Comprehensive result of a simulation run
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationResult {
    /// Name of the simulation
    pub simulation_name: String,
    
    /// Start time of the simulation
    pub start_time: DateTime<Utc>,
    
    /// End time of the simulation
    pub end_time: DateTime<Utc>,
    
    /// Total duration of the simulation
    pub duration: Duration,
    
    /// Overall success rate (0.0 to 1.0)
    pub overall_success_rate: f64,
    
    /// Mission results
    pub mission_results: Vec<MissionResult>,
    
    /// Combat engagement outcomes
    pub combat_outcomes: Vec<CombatOutcome>,
    
    /// Electronic warfare effectiveness metrics
    pub ew_metrics: EWMetrics,
    
    /// Event processing results
    pub event_results: Vec<EventResult>,
    
    /// Performance statistics
    pub performance_stats: PerformanceStats,
    
    /// Analysis and insights
    pub analysis: SimulationAnalysis,
    
    /// Raw data for further analysis
    pub raw_data: RawSimulationData,
}

/// Electronic warfare effectiveness metrics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EWMetrics {
    /// Total jamming attempts
    pub total_jamming_attempts: usize,
    
    /// Successful jamming attempts
    pub successful_jamming_attempts: usize,
    
    /// Jamming success rate (0.0 to 1.0)
    pub jamming_success_rate: f64,
    
    /// Total detection attempts
    pub total_detection_attempts: usize,
    
    /// Successful detection attempts
    pub successful_detection_attempts: usize,
    
    /// Detection success rate (0.0 to 1.0)
    pub detection_success_rate: f64,
    
    /// Electronic protection effectiveness
    pub ep_effectiveness: f64,
    
    /// Average effect strength by type
    pub average_effect_strength: HashMap<EffectType, f64>,
    
    /// Total effects generated
    pub total_effects: usize,
    
    /// Effects by type
    pub effects_by_type: HashMap<EffectType, usize>,
}

/// Performance statistics for the simulation
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PerformanceStats {
    /// Total events processed
    pub total_events_processed: usize,
    
    /// Average event processing time in milliseconds
    pub avg_event_processing_time_ms: f64,
    
    /// Maximum event processing time in milliseconds
    pub max_event_processing_time_ms: f64,
    
    /// Total simulation time in milliseconds
    pub total_simulation_time_ms: f64,
    
    /// Events processed per second
    pub events_per_second: f64,
    
    /// Memory usage statistics
    pub memory_usage: MemoryUsage,
}

/// Memory usage statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MemoryUsage {
    /// Peak memory usage in bytes
    pub peak_memory_bytes: usize,
    
    /// Average memory usage in bytes
    pub avg_memory_bytes: usize,
    
    /// Memory usage at end of simulation in bytes
    pub final_memory_bytes: usize,
}

/// Analysis and insights from the simulation
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SimulationAnalysis {
    /// Key findings from the simulation
    pub key_findings: Vec<String>,
    
    /// Recommendations based on results
    pub recommendations: Vec<String>,
    
    /// Identified strengths
    pub strengths: Vec<String>,
    
    /// Identified weaknesses
    pub weaknesses: Vec<String>,
    
    /// Lessons learned
    pub lessons_learned: Vec<String>,
    
    /// Statistical significance of results
    pub statistical_confidence: f64,
    
    /// Comparison with baseline or previous runs
    pub comparison_data: Option<ComparisonData>,
}

/// Comparison data with baseline or previous simulations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonData {
    /// Baseline simulation name
    pub baseline_name: String,
    
    /// Improvement in overall success rate
    pub success_rate_improvement: f64,
    
    /// Improvement in jamming effectiveness
    pub jamming_improvement: f64,
    
    /// Improvement in detection capability
    pub detection_improvement: f64,
    
    /// Performance improvement
    pub performance_improvement: f64,
    
    /// Summary of changes
    pub change_summary: String,
}

/// Raw simulation data for detailed analysis
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RawSimulationData {
    /// All effects generated during simulation
    pub all_effects: Vec<Effect>,
    
    /// All events that occurred
    pub all_events: Vec<Event>,
    
    /// Timeline of key actions
    pub action_timeline: Vec<ActionRecord>,
    
    /// Platform status throughout simulation
    pub platform_status_history: Vec<PlatformStatusRecord>,
    
    /// Communication events
    pub communication_events: Vec<CommunicationRecord>,
}

/// Record of an action taken during simulation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionRecord {
    /// Time of the action
    pub time: DateTime<Utc>,
    
    /// Type of action
    pub action_type: String,
    
    /// Actor (platform, system, etc.)
    pub actor: String,
    
    /// Target (if applicable)
    pub target: Option<String>,
    
    /// Result of the action
    pub result: String,
    
    /// Additional details
    pub details: HashMap<String, String>,
}

/// Record of platform status at a point in time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformStatusRecord {
    /// Time of the record
    pub time: DateTime<Utc>,
    
    /// Platform identifier
    pub platform_id: String,
    
    /// Platform status
    pub status: String,
    
    /// Position (if applicable)
    pub position: Option<(f64, f64, f64)>, // lat, lon, alt
    
    /// Operational status
    pub operational_status: f64, // 0.0 to 1.0
    
    /// Active systems
    pub active_systems: Vec<String>,
}

/// Record of communication events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunicationRecord {
    /// Time of communication
    pub time: DateTime<Utc>,
    
    /// Sender
    pub sender: String,
    
    /// Receiver
    pub receiver: String,
    
    /// Message type
    pub message_type: String,
    
    /// Success of communication
    pub success: bool,
    
    /// Interference level
    pub interference_level: f64,
}

impl SimulationResult {
    /// Create a new simulation result
    pub fn new(simulation_name: impl Into<String>, start_time: DateTime<Utc>) -> Self {
        SimulationResult {
            simulation_name: simulation_name.into(),
            start_time,
            end_time: start_time,
            duration: Duration::zero(),
            overall_success_rate: 0.0,
            mission_results: Vec::new(),
            combat_outcomes: Vec::new(),
            ew_metrics: EWMetrics::default(),
            event_results: Vec::new(),
            performance_stats: PerformanceStats::default(),
            analysis: SimulationAnalysis::default(),
            raw_data: RawSimulationData::default(),
        }
    }
    
    /// Finalize the simulation result
    pub fn finalize(&mut self, end_time: DateTime<Utc>) {
        self.end_time = end_time;
        self.duration = end_time - self.start_time;
        self.calculate_metrics();
        self.generate_analysis();
    }
    
    /// Calculate overall metrics from individual results
    fn calculate_metrics(&mut self) {
        // Calculate overall success rate
        if !self.mission_results.is_empty() {
            self.overall_success_rate = self.mission_results.iter()
                .map(|result| result.success_rate)
                .sum::<f64>() / self.mission_results.len() as f64;
        }
        
        // Calculate EW metrics
        self.calculate_ew_metrics();
        
        // Calculate performance stats
        self.calculate_performance_stats();
    }
    
    /// Calculate electronic warfare metrics
    fn calculate_ew_metrics(&mut self) {
        // Count effects by type
        for effect in &self.raw_data.all_effects {
            *self.ew_metrics.effects_by_type.entry(effect.effect_type).or_insert(0) += 1;
            
            // Calculate average effect strength
            let current_avg = self.ew_metrics.average_effect_strength.get(&effect.effect_type).unwrap_or(&0.0);
            let current_count = self.ew_metrics.effects_by_type.get(&effect.effect_type).unwrap_or(&1);
            let new_avg = (current_avg * (*current_count as f64 - 1.0) + effect.effectiveness) / *current_count as f64;
            self.ew_metrics.average_effect_strength.insert(effect.effect_type, new_avg);
        }
        
        self.ew_metrics.total_effects = self.raw_data.all_effects.len();
        
        // Calculate success rates from combat outcomes
        let total_jamming: usize = self.combat_outcomes.iter()
            .map(|outcome| if outcome.jamming_success_rate > 0.5 { 1 } else { 0 })
            .sum();
        
        let total_detection: usize = self.combat_outcomes.iter()
            .map(|outcome| if outcome.detection_success_rate > 0.5 { 1 } else { 0 })
            .sum();
        
        if !self.combat_outcomes.is_empty() {
            self.ew_metrics.jamming_success_rate = total_jamming as f64 / self.combat_outcomes.len() as f64;
            self.ew_metrics.detection_success_rate = total_detection as f64 / self.combat_outcomes.len() as f64;
        }
    }
    
    /// Calculate performance statistics
    fn calculate_performance_stats(&mut self) {
        self.performance_stats.total_events_processed = self.event_results.len();
        
        if !self.event_results.is_empty() {
            self.performance_stats.avg_event_processing_time_ms = self.event_results.iter()
                .map(|result| result.processing_time_ms)
                .sum::<f64>() / self.event_results.len() as f64;
                
            self.performance_stats.max_event_processing_time_ms = self.event_results.iter()
                .map(|result| result.processing_time_ms)
                .fold(0.0, f64::max);
        }
        
        self.performance_stats.total_simulation_time_ms = self.duration.num_milliseconds() as f64;
        
        if self.performance_stats.total_simulation_time_ms > 0.0 {
            self.performance_stats.events_per_second = 
                (self.performance_stats.total_events_processed as f64 * 1000.0) / 
                self.performance_stats.total_simulation_time_ms;
        }
    }
    
    /// Generate analysis and insights
    fn generate_analysis(&mut self) {
        // Generate key findings
        if self.overall_success_rate > 0.8 {
            self.analysis.key_findings.push("High overall mission success rate achieved".to_string());
        } else if self.overall_success_rate < 0.4 {
            self.analysis.key_findings.push("Low overall mission success rate - requires investigation".to_string());
        }
        
        if self.ew_metrics.jamming_success_rate > 0.7 {
            self.analysis.strengths.push("Effective jamming capabilities demonstrated".to_string());
        } else {
            self.analysis.weaknesses.push("Jamming effectiveness below optimal levels".to_string());
        }
        
        if self.ew_metrics.detection_success_rate > 0.7 {
            self.analysis.strengths.push("Strong detection and surveillance capabilities".to_string());
        } else {
            self.analysis.weaknesses.push("Detection capabilities need improvement".to_string());
        }
        
        // Generate recommendations
        if self.ew_metrics.jamming_success_rate < 0.5 {
            self.analysis.recommendations.push("Consider upgrading jamming systems or tactics".to_string());
        }
        
        if self.performance_stats.avg_event_processing_time_ms > 100.0 {
            self.analysis.recommendations.push("Optimize event processing for better performance".to_string());
        }
        
        // Set statistical confidence based on sample size
        let total_samples = self.mission_results.len() + self.combat_outcomes.len();
        self.analysis.statistical_confidence = match total_samples {
            0..=5 => 0.3,
            6..=20 => 0.6,
            21..=50 => 0.8,
            _ => 0.95,
        };
    }
    
    /// Generate a summary report
    pub fn summary_report(&self) -> String {
        format!(
            "Simulation: {}\n\
             Duration: {:.1} minutes\n\
             Overall Success Rate: {:.1}%\n\
             Missions Completed: {}\n\
             Jamming Success Rate: {:.1}%\n\
             Detection Success Rate: {:.1}%\n\
             Events Processed: {}\n\
             Average Event Processing: {:.2}ms\n\
             Statistical Confidence: {:.1}%",
            self.simulation_name,
            self.duration.num_minutes() as f64,
            self.overall_success_rate * 100.0,
            self.mission_results.len(),
            self.ew_metrics.jamming_success_rate * 100.0,
            self.ew_metrics.detection_success_rate * 100.0,
            self.performance_stats.total_events_processed,
            self.performance_stats.avg_event_processing_time_ms,
            self.analysis.statistical_confidence * 100.0
        )
    }
}
