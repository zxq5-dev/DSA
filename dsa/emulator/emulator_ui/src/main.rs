use clap::Parser;

use dsa::args::DsaArgs;
use dsa::run_app;
use emulator_core::{DsaImplementation, EmulatorController, processor::Emulator};

fn main() {
    let args = DsaArgs::parse();

    let mut emulator = Emulator::new();
    emulator.apply_memory_map(args.get_memory_map());
    let controller = EmulatorController::new(Box::new(emulator));

    run_app(controller).unwrap();
}