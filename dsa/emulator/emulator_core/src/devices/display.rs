use crate::EmulatorHandle;
use crate::memory::PhysAddr;

pub struct Display {
    width: u32,
    height: u32,
    addr: PhysAddr,

    emulator: EmulatorHandle,
    buffer: Vec<u8>,
}

impl Display {
    pub fn new(width: u32, height: u32, addr: PhysAddr, emulator: EmulatorHandle) -> Self {
        Self {
            width,
            height,
            addr,
            emulator,
            buffer: Vec::new(),
        }
    }

    pub fn width(&self) -> usize {
        self.width as usize
    }

    pub fn height(&self) -> usize {
        self.height as usize
    }


    pub fn changed(&mut self) -> bool {
        let temp = self.read();
        if temp != self.buffer {
            self.buffer = temp;
            return true;
        }
        false
    }

    pub fn read(&mut self) -> Vec<u8> {
        self.emulator.mem_read(self.addr, self.width * self.height)
    }
}