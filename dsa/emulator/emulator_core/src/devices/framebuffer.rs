use crate::EmulatorHandle;
use crate::memory::PhysAddr;

pub struct FrameBuffer {
    width: usize,
    height: usize,
    addr: PhysAddr,

    emulator: EmulatorHandle,
}

impl FrameBuffer {
    pub fn new(width: u32, height: u32, addr: PhysAddr, emulator: EmulatorHandle) -> Self {
        let width = width as usize;
        let height = height as usize;
        Self {
            width,
            height,
            addr,
            emulator,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn read(&self) -> Vec<u8> {
        self.emulator.mem_read(self.addr, ( self.width * self.height * 4 ) as u32)
    }
}