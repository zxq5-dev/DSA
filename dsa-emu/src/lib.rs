#![feature(likely_unlikely)]
#![feature(ptr_as_ref_unchecked)]

pub mod args;
mod common;
mod memory;
mod processor;

pub use {memory::MemoryMap, processor::processor::Emulator, processor::state::SharedState};

pub use memory::ram::*;
