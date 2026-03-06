#![feature(likely_unlikely)]

pub mod args;
mod common;
pub mod config;
pub mod io;
mod memory;
mod processor;

pub use {config::MemoryMap, processor::processor::Emulator, processor::state::SharedState};

pub use memory::ram::*;
