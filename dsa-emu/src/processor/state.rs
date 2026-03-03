use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU8},
};

use arc_swap::ArcSwap;

pub struct SharedState {
    pub proc: ArcSwap<ProcessorSnapshot>,

    pub running: AtomicBool,
    pub interrupt: AtomicU8,
}

impl SharedState {
    pub fn new() -> Self {
        Self {
            proc: ArcSwap::new(Arc::new(ProcessorSnapshot::default())),

            running: AtomicBool::new(true),
            interrupt: AtomicU8::new(0),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProcessorSnapshot {
    pub gp_registers: [u32; 16],
}

impl Default for ProcessorSnapshot {
    fn default() -> Self {
        Self {
            gp_registers: [0; 16],
        }
    }
}
