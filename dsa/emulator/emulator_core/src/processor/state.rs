use std::sync::{Arc, atomic::AtomicBool, mpsc};
use std::sync::atomic::AtomicIsize;
use arc_swap::ArcSwap;

use crate::processor::processor::ProcessorSnapshot;

use super::interrupts::Interrupt;

pub struct SharedState {
    pub proc: ArcSwap<ProcessorSnapshot>,

    pub goto: AtomicIsize,
    pub reseting: AtomicBool,
    pub paused: AtomicBool,
    pub update_req: AtomicBool,
    pub interrupt_queue: mpsc::Sender<Interrupt>,
}

impl SharedState {
    pub fn new(sender: mpsc::Sender<Interrupt>) -> Self {
        Self {
            reseting: AtomicBool::new(false),
            proc: ArcSwap::new(Arc::new(ProcessorSnapshot::default())),

            goto: AtomicIsize::new(-1),
            paused: AtomicBool::new(true),
            interrupt_queue: sender,
            update_req: AtomicBool::new(false),
        }
    }
}
