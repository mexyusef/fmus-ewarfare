# fmus-ewarfare

A Rust library for modeling electronic warfare capabilities, tactics, and combat scenarios.

## Overview

`fmus-ewarfare` provides a robust foundation for simulation, analysis, and training in military electronic warfare contexts. The library offers a rich set of tools for modeling EW systems, platforms, combat scenarios, and doctrine.

## Features

- **Electronic Warfare Systems**: Model jamming, deception, electronic support/protection capabilities
- **Platform Integration**: Aircraft, ships, ground vehicles, fixed sites, drones, satellites
- **Combat Modeling**: Tactics, missions, engagements, and force composition
- **Doctrine Implementation**: Rules of engagement, tactical doctrine for different countries
- **Simulation**: Comprehensive simulation framework for evaluating EW effectiveness

## Installation

Add `fmus-ewarfare` to your `Cargo.toml`:

```toml
[dependencies]
fmus-ewarfare = "1.0.0"
```

## Example Usage

```rust
use fmus_ewarfare::prelude::*;

fn main() {
    // Create an EW system
    let jammer = factories::an_alq_99();
    
    // Use the jammer to create an effect
    let effect = jammer.jam("radar", Frequency::from_ghz(10.0), 0.8);
    
    println!("Jamming effect: {}", effect);
}
```

## Core Philosophy

- **Human-oriented**: Intuitive APIs that match human understanding of warfare concepts
- **Great DX**: Consistent patterns, comprehensive documentation, helpful errors
- **Terse/brief API**: Minimize boilerplate while maintaining clarity
- **Memorable**: Naming conventions that are easy to recall and understand
- **Scalable**: From small tactical engagements to theater-wide operations
- **Modular**: Components that can be used independently or integrated seamlessly

## Documentation

API documentation can be found at [docs.rs/fmus-ewarfare](https://docs.rs/fmus-ewarfare).

## License

This project is licensed under the MIT License - see the LICENSE file for details. 