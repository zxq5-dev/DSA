use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU8},
    mpsc,
};

use crate::processor::processor::ProcessorSnapshot;
use arc_swap::ArcSwap;

pub struct SharedState {
    pub proc: ArcSwap<ProcessorSnapshot>,

    pub running: AtomicBool,
    pub update_req: AtomicBool,

    sender: mpsc::Sender<u8>,
}

impl SharedState {
    pub fn new(sender: mpsc::Sender<u8>) -> Self {
        Self {
            proc: ArcSwap::new(Arc::new(ProcessorSnapshot::default())),

            running: AtomicBool::new(true),
            sender: sender,
            update_req: AtomicBool::new(false),
        }
    }
}
