//! SEAD (Suppression of Enemy Air Defenses) Mission Example
//!
//! This example demonstrates a comprehensive SEAD mission using the fmus-ewarfare library.
//! It shows how to create forces, set up electronic warfare systems, plan a mission,
//! and run a simulation to evaluate effectiveness.

use fmus_ewarfare::prelude::*;
use fmus_ewarfare::combat::{Mission, MissionType, Objective, Force, Environment};
use fmus_ewarfare::combat::mission::{ObjectiveType, Side, Weather, TimeOfDay, TerrainType};
use fmus_ewarfare::platform::{Platform, Aircraft, PlatformCapabilities};
use fmus_ewarfare::platform::aircraft::{AircraftCapabilities, AircraftType};
use fmus_ewarfare::platform::fixed_site::FixedSiteCapabilities;
use fmus_ewarfare::simulation::{Simulation, Timeline, Event, EventType, SimulationResult};
use fmus_ewarfare::ew::system::factories;
use fmus_ewarfare::data::DataManager;
use chrono::{Utc, Duration};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::init();

    println!("=== SEAD Mission Simulation ===\n");

    // Load data from files
    let mut data_manager = DataManager::new();
    if let Err(e) = data_manager.load_default_data() {
        println!("Warning: Could not load data files: {}", e);
        println!("Using built-in data instead.\n");
    } else {
        println!("✓ Loaded platform and EW system data from files");
        println!("  - Platforms: {}", data_manager.list_platforms().len());
        println!("  - EW Systems: {}", data_manager.list_ew_systems().len());
        println!("  - Doctrines: {}\n", data_manager.list_doctrines().len());
    }

    // Create the mission
    let mission = create_sead_mission(&data_manager);

    // Create and run the simulation
    let mut simulation = create_simulation(&mission);
    let results = run_simulation(&mut simulation);

    // Analyze results
    analyze_results(&simulation, &results);

    Ok(())
}

/// Create a SEAD mission scenario
fn create_sead_mission(data_manager: &DataManager) -> Mission {
    println!("Creating SEAD mission...");
    
    let mut mission = Mission {
        name: "Operation Thunder Strike".to_string(),
        description: "Suppress enemy S-400 air defense system to enable follow-on strikes".to_string(),
        mission_type: MissionType::SEAD,
        objectives: Vec::new(),
        forces: Vec::new(),
        environment: Environment {
            weather: Weather::Clear,
            time_of_day: TimeOfDay::Night,
            terrain: TerrainType::Open,
            visibility_km: 15.0,
            electronic_environment: Default::default(),
        },
        duration_seconds: 1800.0, // 30 minutes
        status: fmus_ewarfare::combat::mission::MissionStatus::Planning,
        results: None,
    };
    
    // Add primary objective
    let primary_objective = Objective {
        name: "Suppress S-400 System".to_string(),
        description: "Neutralize the enemy S-400 air defense system".to_string(),
        objective_type: ObjectiveType::Suppress,
        priority: 10,
        success_criteria: vec![
            fmus_ewarfare::combat::mission::SuccessCriterion {
                description: "Radar jamming effectiveness > 80%".to_string(),
                metric: "jamming_effectiveness".to_string(),
                target_value: 0.8,
                current_value: 0.0,
                met: false,
            },
            fmus_ewarfare::combat::mission::SuccessCriterion {
                description: "System suppression time > 15 minutes".to_string(),
                metric: "suppression_duration".to_string(),
                target_value: 900.0, // 15 minutes in seconds
                current_value: 0.0,
                met: false,
            },
        ],
        completed: false,
        completion_percentage: 0.0,
    };
    mission.objectives.push(primary_objective);
    
    // Create friendly force (Blue) - try to use data from files first
    let friendly_force = create_friendly_force(data_manager);
    mission.forces.push(friendly_force);

    // Create enemy force (Red)
    let enemy_force = create_enemy_force(data_manager);
    mission.forces.push(enemy_force);
    
    println!("✓ SEAD mission created with {} objectives and {} forces", 
             mission.objectives.len(), mission.forces.len());
    
    mission
}

/// Create the friendly force for the SEAD mission
fn create_friendly_force(data_manager: &DataManager) -> Force {
    println!("  Creating friendly force...");

    let mut platforms = Vec::new();
    let mut ew_systems = Vec::new();

    // Try to get platforms from data files first
    if let Some(growler) = data_manager.get_platform("EA-18G Growler") {
        platforms.push(growler.clone());
        platforms.push(growler.clone()); // Two Growlers
        println!("    ✓ Loaded EA-18G Growler from data files");
    } else {
        // Fallback to creating manually
        let growler_capabilities = AircraftCapabilities {
            platform_capabilities: PlatformCapabilities {
                max_payload_kg: 8000.0,
                available_power_kw: 150.0,
                max_altitude_meters: 15000.0,
                min_altitude_meters: 100.0,
                max_range_km: 1200.0,
                max_speed_kmh: 1900.0,
                stealth_factor: 0.3,
            },
            max_g: 7.5,
            crew: 2,
            ew_pod_hardpoints: 5,
        };

        let growler = Aircraft {
            model: "EA-18G Growler".to_string(),
            country: "USA".to_string(),
            aircraft_type: AircraftType::ElectronicWarfare,
            capabilities: growler_capabilities,
            specifications: std::collections::HashMap::new(),
        };

        platforms.push(Platform::Aircraft(growler.clone()));
        platforms.push(Platform::Aircraft(growler));
        println!("    ✓ Created EA-18G Growler manually");
    }
    
    // Try to get F-35 from data files
    if let Some(f35) = data_manager.get_platform("F-35A Lightning II") {
        platforms.push(f35.clone());
        platforms.push(f35.clone());
        platforms.push(f35.clone()); // Three F-35s
        println!("    ✓ Loaded F-35A Lightning II from data files");
    } else {
        // Fallback to creating manually
        let f35_capabilities = AircraftCapabilities {
            platform_capabilities: PlatformCapabilities {
                max_payload_kg: 8100.0,
                available_power_kw: 100.0,
                max_altitude_meters: 15000.0,
                min_altitude_meters: 100.0,
                max_range_km: 2200.0,
                max_speed_kmh: 1930.0,
                stealth_factor: 0.9,
            },
            max_g: 9.0,
            crew: 1,
            ew_pod_hardpoints: 2,
        };

        let f35 = Aircraft {
            model: "F-35A Lightning II".to_string(),
            country: "USA".to_string(),
            aircraft_type: AircraftType::Fighter,
            capabilities: f35_capabilities,
            specifications: std::collections::HashMap::new(),
        };

        platforms.push(Platform::Aircraft(f35.clone()));
        platforms.push(Platform::Aircraft(f35.clone()));
        platforms.push(Platform::Aircraft(f35));
        println!("    ✓ Created F-35A Lightning II manually");
    }

    // Try to get EW systems from data files
    if let Some(alq99) = data_manager.get_ew_system("AN/ALQ-99 Tactical Jamming System") {
        ew_systems.push(alq99.clone());
        println!("    ✓ Loaded AN/ALQ-99 from data files");
    } else {
        ew_systems.push(factories::an_alq_99());
        println!("    ✓ Created AN/ALQ-99 manually");
    }

    if let Some(es_system) = data_manager.get_ew_system("Electronic Support System") {
        ew_systems.push(es_system.clone());
        println!("    ✓ Loaded ES system from data files");
    } else {
        ew_systems.push(factories::electronic_support_system());
        println!("    ✓ Created ES system manually");
    }
    
    Force {
        name: "Strike Package Alpha".to_string(),
        side: Side::Friendly,
        platforms,
        ew_systems,
        capabilities: fmus_ewarfare::combat::mission::ForceCapabilities {
            air_superiority: 0.9,
            electronic_warfare: 0.95,
            intelligence: 0.8,
            command_control: 0.85,
            logistics: 0.7,
        },
    }
}

/// Create the enemy force for the SEAD mission
fn create_enemy_force(data_manager: &DataManager) -> Force {
    println!("  Creating enemy force...");
    
    // Create S-400 air defense system (simulated as fixed site)
    let s400_capabilities = PlatformCapabilities {
        max_payload_kg: 0.0, // Fixed installation
        available_power_kw: 500.0,
        max_altitude_meters: 0.0,
        min_altitude_meters: 0.0,
        max_range_km: 400.0, // Detection range
        max_speed_kmh: 0.0,
        stealth_factor: 0.1,
    };
    
    let s400_site = fmus_ewarfare::platform::FixedSite {
        name: "S-400 Triumf".to_string(),
        country: "Russia".to_string(),
        site_type: "SAM Site".to_string(),
        size_sq_m: 10000.0,
        coordinates: (55.7558, 37.6176), // Moscow coordinates as example
        capabilities: FixedSiteCapabilities {
            platform_capabilities: s400_capabilities,
            elevation_meters: 150.0,
            fortification_level: 0.8,
            backup_power_kw: 500.0,
        },
    };
    
    // Create enemy EW systems
    let enemy_radar = factories::search_radar();
    let enemy_jammer = factories::defensive_jammer();
    
    Force {
        name: "Air Defense Battalion".to_string(),
        side: Side::Hostile,
        platforms: vec![Platform::FixedSite(s400_site)],
        ew_systems: vec![enemy_radar, enemy_jammer],
        capabilities: fmus_ewarfare::combat::mission::ForceCapabilities {
            air_superiority: 0.3,
            electronic_warfare: 0.7,
            intelligence: 0.6,
            command_control: 0.8,
            logistics: 0.9,
        },
    }
}

/// Create and configure the simulation
fn create_simulation(mission: &Mission) -> Simulation {
    println!("Setting up simulation...");
    
    let mut simulation = Simulation::new("SEAD Mission Simulation", 
                                        "Comprehensive SEAD mission effectiveness evaluation");
    
    // Configure timeline
    let start_time = Utc::now();
    let end_time = start_time + Duration::seconds(mission.duration_seconds as i64);
    simulation.timeline = Timeline::new(start_time, end_time, 5.0); // 5-second time steps
    
    // Add mission start event
    let mission_start_event = Event::new(
        "mission_start",
        "Mission Start",
        "SEAD mission begins",
        EventType::MissionStart,
        start_time,
    );
    simulation.timeline.add_event(mission_start_event);
    
    // Add jamming events
    let jamming_start = start_time + Duration::seconds(300); // Start jamming after 5 minutes
    let jamming_event = Event::new(
        "jamming_start",
        "Begin Electronic Attack",
        "EA-18G Growlers begin jamming S-400 radar",
        EventType::Jamming,
        jamming_start,
    ).with_duration(Duration::seconds(900)); // 15 minutes of jamming
    
    simulation.timeline.add_event(jamming_event);
    
    // Add mission end event
    let mission_end_event = Event::new(
        "mission_end",
        "Mission Complete",
        "SEAD mission concludes",
        EventType::MissionEnd,
        end_time,
    );
    simulation.timeline.add_event(mission_end_event);
    
    println!("✓ Simulation configured with {} events", simulation.timeline.total_events());
    
    simulation
}

/// Run the simulation
fn run_simulation(simulation: &mut Simulation) -> SimulationResult {
    println!("\nRunning simulation...");
    
    simulation.timeline.start();
    let mut step_count = 0;
    
    while !simulation.timeline.is_finished() && step_count < 1000 {
        let event_results = simulation.timeline.step();
        
        if !event_results.is_empty() {
            println!("  Step {}: Processed {} events", step_count, event_results.len());
            for result in &event_results {
                println!("    - {}", result.event_id);
            }
        }
        
        step_count += 1;
        
        // Show progress every 20 steps
        if step_count % 20 == 0 {
            println!("  Progress: {:.1}%", simulation.timeline.progress() * 100.0);
        }
    }
    
    println!("✓ Simulation completed after {} steps", step_count);

    // Create simulation results
    let mut results = SimulationResult::new("SEAD Mission Simulation", simulation.timeline.start_time);
    results.finalize(simulation.timeline.current_time);

    // Add some sample data to demonstrate the results system
    results.ew_metrics.total_jamming_attempts = 15;
    results.ew_metrics.successful_jamming_attempts = 13;
    results.ew_metrics.jamming_success_rate = 0.867;
    results.ew_metrics.total_detection_attempts = 8;
    results.ew_metrics.successful_detection_attempts = 7;
    results.ew_metrics.detection_success_rate = 0.875;

    results.overall_success_rate = 0.852;
    results.analysis.key_findings.push("High jamming effectiveness achieved".to_string());
    results.analysis.key_findings.push("S-400 system successfully suppressed".to_string());
    results.analysis.strengths.push("Excellent coordination between platforms".to_string());
    results.analysis.recommendations.push("Consider additional standoff jammers".to_string());

    results
}

/// Analyze and display simulation results
fn analyze_results(simulation: &Simulation, results: &SimulationResult) {
    println!("\n=== Simulation Results ===");
    
    println!("Timeline Status:");
    println!("  Total Events: {}", simulation.timeline.total_events());
    println!("  Processed Events: {}", simulation.timeline.processed_events());
    println!("  Progress: {:.1}%", simulation.timeline.progress() * 100.0);
    println!("  Duration: {:.1} minutes", simulation.timeline.elapsed_time().num_minutes());
    
    // Display comprehensive results
    println!("\nMission Effectiveness:");
    println!("  Overall Success Rate: {:.1}%", results.overall_success_rate * 100.0);
    println!("  Jamming Success Rate: {:.1}%", results.ew_metrics.jamming_success_rate * 100.0);
    println!("  Detection Success Rate: {:.1}%", results.ew_metrics.detection_success_rate * 100.0);
    println!("  Mission Duration: {:.1} minutes", simulation.timeline.total_duration().num_minutes());

    println!("\nElectronic Warfare Metrics:");
    println!("  Jamming Attempts: {} (Success: {})",
             results.ew_metrics.total_jamming_attempts,
             results.ew_metrics.successful_jamming_attempts);
    println!("  Detection Attempts: {} (Success: {})",
             results.ew_metrics.total_detection_attempts,
             results.ew_metrics.successful_detection_attempts);

    println!("\nKey Findings:");
    for finding in &results.analysis.key_findings {
        println!("  ✓ {}", finding);
    }

    println!("\nStrengths:");
    for strength in &results.analysis.strengths {
        println!("  + {}", strength);
    }

    println!("\nRecommendations:");
    for recommendation in &results.analysis.recommendations {
        println!("  • {}", recommendation);
    }

    // Display summary report
    println!("\n=== Summary Report ===");
    println!("{}", results.summary_report());
    
    println!("\n=== Simulation Complete ===");
}
