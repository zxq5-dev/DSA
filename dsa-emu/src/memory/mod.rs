use serde::{Deserialize, Serialize};

use crate::{RandomAccessMemory, memory::mmu::MMU, processor::processor::Emulator};

mod cache;
pub mod mmu;
pub mod ram;
mod tlb;

pub type VirtAddr = u32;
pub type PhysAddr = u32;

pub enum FaultInfo {
    PageFault,
}
