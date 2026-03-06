use std::ops::{Deref, DerefMut};

use crate::memory::PhysAddr;

#[cfg(feature = "mainstore-arraymap")]
pub mod arraymap;
#[cfg(feature = "mainstore-arraymap")]
pub use arraymap::ArrayStore;

#[cfg(feature = "mainstore-hashmap")]
pub mod hashmap;
#[cfg(feature = "mainstore-hashmap")]
pub use hashmap::HashStore;

#[cfg(feature = "mainstore-stackarray")]
pub mod stackarray;
#[cfg(feature = "mainstore-stackarray")]
pub use stackarray::StackArrayStore;

#[cfg(feature = "mainstore-bulkalloc")]
pub mod bulkalloc;
#[cfg(feature = "mainstore-bulkalloc")]
pub use bulkalloc::BulkAllocStore;

#[cfg(feature = "mainstore-prealloc")]
pub mod prealloc;
#[cfg(feature = "mainstore-prealloc")]
pub use prealloc::PreAllocStore;

const NUM_PAGES: usize = 2 << 20;

#[repr(transparent)]
#[derive(Clone)]
pub struct Page([u8; 4096]);

impl Page {
    pub const SIZE: usize = 4096;
    pub const MASK: u32 = 0xFFF;
    pub const ZERO: Self = Page::zeroed();

    pub const fn zeroed() -> Self {
        Self([0; 4096])
    }

    pub const fn from(data: [u8; 4096]) -> Self {
        Self(data)
    }
}

impl Deref for Page {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Page {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[inline(always)]
const fn idx(addr: PhysAddr) -> (usize, usize) {
    ((addr >> 12) as usize, (addr & 0xFFF) as usize)
}

pub trait RandomAccessMemory {
    fn read_byte(&self, addr: PhysAddr) -> u8;

    fn write_byte(&mut self, addr: PhysAddr, value: u8);

    fn read_word(&self, addr: PhysAddr) -> u32;

    fn write_word(&mut self, addr: PhysAddr, value: u32);

    fn read_page(&self, addr: PhysAddr) -> &Page;

    fn write_page(&mut self, addr: PhysAddr, value: &Page);
}
