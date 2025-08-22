//! Example demonstrating electronic warfare jamming effectiveness
//!
//! This example shows how to create and use electronic warfare systems to
//! calculate jamming effectiveness against different targets.

use fmus_ewarfare::prelude::*;
use fmus_ewarfare::ew::capability::jamming::{JammingTarget, JammingTechnique, NoiseJammingTechnique};

/// Simple radar target that can be jammed
struct RadarTarget {
    name: String,
    frequency: Frequency,
    vulnerability: f64, // 0.0 = not vulnerable, 1.0 = extremely vulnerable
}

impl RadarTarget {
    fn new(name: impl Into<String>, frequency_ghz: f64, vulnerability: f64) -> Self {
        RadarTarget {
            name: name.into(),
            frequency: Frequency::from_ghz(frequency_ghz),
            vulnerability: vulnerability.min(1.0).max(0.0),
        }
    }
}

impl JammingTarget for RadarTarget {
    fn vulnerability_to(&self, technique: &JammingTechnique) -> f64 {
        // Different radar systems have different vulnerabilities to jamming techniques
        match technique {
            JammingTechnique::NoiseJamming(NoiseJammingTechnique::Broadband) => self.vulnerability * 0.9,
            JammingTechnique::NoiseJamming(NoiseJammingTechnique::Narrowband) => self.vulnerability * 0.7,
            JammingTechnique::NoiseJamming(_) => self.vulnerability * 0.8,
            JammingTechnique::DeceptiveJamming(_) => self.vulnerability * 0.95,
            JammingTechnique::BarrageJamming => self.vulnerability * 0.85,
            JammingTechnique::SpotJamming => self.vulnerability * 1.0,
            JammingTechnique::SweepJamming => self.vulnerability * 0.6,
            JammingTechnique::RepeatJamming => self.vulnerability * 0.7,
            JammingTechnique::VelocityGateStealingJamming => self.vulnerability * 0.9,
            JammingTechnique::RangeGateStealingJamming => self.vulnerability * 0.85,
        }
    }
}

fn main() {
    println!("FMUS Electronic Warfare - Jamming Effectiveness Example");
    println!("------------------------------------------------------");
    
    // Create EW systems
    let growler_jammer = factories::an_alq_99();
    let khibiny_jammer = factories::khibiny();
    
    // Create radar targets
    let targets = vec![
        RadarTarget::new("Search Radar (Low Vulnerability)", 5.0, 0.3),
        RadarTarget::new("Fire Control Radar (Medium Vulnerability)", 10.0, 0.6),
        RadarTarget::new("Air Defense Radar (High Vulnerability)", 8.0, 0.9),
    ];
    
    // Test jamming techniques
    let techniques = vec![
        JammingTechnique::NoiseJamming(NoiseJammingTechnique::Broadband),
        JammingTechnique::SpotJamming,
        JammingTechnique::DeceptiveJamming(DeceptiveJammingTechnique::FalseTarget),
    ];
    
    // Calculate effectiveness for each jammer, target, and technique
    println!("\nAN/ALQ-99 Jamming System Results:");
    test_jamming_effectiveness(&growler_jammer, &targets, &techniques);
    
    println!("\nKhibiny Jamming System Results:");
    test_jamming_effectiveness(&khibiny_jammer, &targets, &techniques);
}

/// Test jamming effectiveness for all combinations of targets and techniques
fn test_jamming_effectiveness(
    jammer: &EWSystem,
    targets: &[RadarTarget],
    techniques: &[JammingTechnique],
) {
    for target in targets {
        println!("\nTarget: {} ({} GHz)", target.name, target.frequency.ghz());
        
        for technique in techniques {
            // For simplicity, we're using full power allocation (1.0)
            let power_allocation = 1.0;
            
            // For a real system, we'd use the JammingCapability's calculate_effectiveness
            // but for this example we're using a simplified approach
            let jamming_capabilities = jammer.capabilities_of_type("jamming");
            if jamming_capabilities.is_empty() {
                println!("  System lacks jamming capability");
                continue;
            }
            
            // Check if jammer can operate at target frequency
            if !jammer.can_operate_at(&target.frequency) {
                println!("  Cannot jam at {} GHz (outside frequency range)", target.frequency.ghz());
                continue;
            }
            
            // Calculate basic effectiveness
            let base_effectiveness = match technique {
                JammingTechnique::NoiseJamming(noise_type) => match noise_type {
                    NoiseJammingTechnique::Broadband => 0.65,
                    NoiseJammingTechnique::Narrowband => 0.85,
                    NoiseJammingTechnique::Bandpass => 0.75,
                    NoiseJammingTechnique::Pulsed => 0.80,
                },
                JammingTechnique::DeceptiveJamming(_) => 0.80,
                JammingTechnique::BarrageJamming => 0.7,
                JammingTechnique::SpotJamming => 0.9,
                JammingTechnique::SweepJamming => 0.6,
                JammingTechnique::RepeatJamming => 0.75,
                JammingTechnique::VelocityGateStealingJamming => 0.85,
                JammingTechnique::RangeGateStealingJamming => 0.8,
            };
            
            // Factor in power allocation and target vulnerability
            let target_vulnerability = target.vulnerability_to(technique);
            let effectiveness = base_effectiveness * power_allocation * target_vulnerability;
            
            println!(
                "  Technique: {:?} - Effectiveness: {:.1}%",
                technique,
                effectiveness * 100.0
            );
        }
    }
} 