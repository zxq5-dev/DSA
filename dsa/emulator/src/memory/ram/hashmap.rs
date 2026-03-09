use fxhash::FxHashMap;

use crate::memory::{PhysAddr, RandomAccessMemory, ram::Page};

pub struct HashStore {
    pages: FxHashMap<PhysAddr, Page>,
}

impl HashStore {
    pub fn new() -> Self {
        Self {
            pages: FxHashMap::default(),
        }
    }

    #[inline(always)]
    const fn segment_addr(addr: PhysAddr) -> (PhysAddr, usize) {
        (addr & !(0xFFF), (addr & 0xFFF) as usize)
    }
}

impl RandomAccessMemory for HashStore {
    #[inline(always)]
    fn read_byte(&self, addr: PhysAddr) -> u8 {
        let (page, offset) = Self::segment_addr(addr);
        self.pages
            .get(&page)
            .map(|p| p.as_ref()[offset])
            .unwrap_or(0)
    }

    #[inline(always)]
    fn read_word(&self, addr: PhysAddr) -> u32 {
        let (page, offset) = Self::segment_addr(addr);
        debug_assert_eq!(offset % 4, 0);
        let page = self.pages.get(&page).unwrap_or(&Page::ZERO);
        u32::from_be_bytes(page[offset..=offset + 3].try_into().unwrap())
    }

    #[inline(always)]
    fn read_page(&self, addr: PhysAddr) -> &Page {
        debug_assert_eq!(addr % 0x1000, 0);
        self.pages.get(&addr).unwrap_or(&Page::ZERO)
    }

    #[inline(always)]
    fn write_byte(&mut self, addr: PhysAddr, value: u8) {
        let (page, offset) = Self::segment_addr(addr);
        self.pages.entry(page).or_insert_with(|| Page::zeroed())[offset] = value;
    }

    #[inline(always)]
    fn write_word(&mut self, addr: PhysAddr, value: u32) {
        let (page, offset) = Self::segment_addr(addr);
        debug_assert_eq!(offset % 4, 0);
        let page = self.pages.entry(page).or_insert_with(|| Page::zeroed());
        page[offset..=offset + 3].copy_from_slice(&value.to_be_bytes());
    }

    #[inline(always)]
    fn write_page(&mut self, addr: PhysAddr, value: &Page) {
        debug_assert_eq!(addr % 0x1000, 0);
        let page = self.pages.entry(addr).or_insert_with(|| Page::zeroed());
        page.0 = value.0;
    }
}
