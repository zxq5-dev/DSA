#![feature(likely_unlikely)]
#![feature(inherent_associated_types)]

pub mod args;
pub mod config;
pub mod io;
mod memory;
mod processor;

pub use {config::MemoryMap, processor::processor::Emulator, processor::state::SharedState};

pub use memory::ram::*;
