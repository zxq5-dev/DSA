#![feature(likely_unlikely)]
#![feature(inherent_associated_types)]
#![feature(str_as_str)]

pub mod args;
pub mod backend;
pub mod config;
pub mod frontend;

pub use backend::memory::ram::*;
pub use backend::{processor::processor::Emulator, processor::state::SharedState};
