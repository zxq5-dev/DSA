#![feature(likely_unlikely)]
#![feature(inherent_associated_types)]

pub mod args;
pub mod backend;
pub mod config;
pub mod frontend;
pub mod io;

pub use backend::memory::ram::*;
pub use backend::{processor::processor::Emulator, processor::state::SharedState};
