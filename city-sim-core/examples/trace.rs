use std::env;
use std::fs;
use std::path::PathBuf;

use city_sim_core::{SimulationEngine, World};
use sim_trace_core::SimulationTrace;

fn main() {
    let mut engine = SimulationEngine::new(World::tiny_commute_city());
    let mut trace = SimulationTrace { ticks: Vec::new() };

    for _ in 0..6 {
        trace.ticks.push(engine.tick_with_trace());
    }

    let output_path = env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../sim-trace-visualizer/trace-data.js")
    });
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).expect("create trace output directory");
    }
    fs::write(&output_path, trace.to_javascript()).expect("write trace output");
    println!("wrote {}", output_path.display());
}
