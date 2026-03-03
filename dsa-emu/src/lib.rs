#![feature(likely_unlikely)]
#![feature(ptr_as_ref_unchecked)]

mod memory;
mod processor;

pub use {
    memory::MemoryMap,
    memory::mainstore::{FastStore, MainStore, RandomAccessMemory},
    processor::processor::Emulator,
    processor::state::SharedState,
};
