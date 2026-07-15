mod cache;
pub mod mmu;
pub mod ram;
mod tlb;

pub type VirtAddr = u32;
pub type PhysAddr = u32;

pub enum FaultInfo {
    PageFault,
}
