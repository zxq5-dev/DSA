use std::{sync::Arc, thread, time::Duration};

use crate::{
    memory::{FaultInfo, MemoryMap, mainstore::MainStore, mmu::MMU},
    processor::{
        interrupts::Interrupt,
        state::{ProcessorSnapshot, SharedState},
    },
};

pub struct Emulator {
    internal_state: ProcessorSnapshot,
    shared_state: Arc<SharedState>,

    mmu: MMU,
    mainstore: MainStore,
}

impl Emulator {
    pub fn new() -> Self {
        Self {
            internal_state: ProcessorSnapshot::default(),
            shared_state: Arc::new(SharedState::new()),
            mmu: MMU::new(),
            mainstore: MainStore::new(),
        }
    }

    pub fn state_handle(&self) -> Arc<SharedState> {
        self.shared_state.clone()
    }

    pub fn run(&mut self) {
        let mut clock = 0;

        let regions = MemoryMap::default();

        self.mmu.paging_enabled(true);
        MemoryMap::identity_map(&mut self.mmu, regions.regions.get(0).unwrap());

        loop {
            thread::sleep(Duration::from_micros(1000));

            match self.mmu.lookup(clock) {
                Ok(addr) => {
                    let x = self.mainstore.read_word(addr);
                    println!("{}", x);
                    self.mainstore.write_word(addr, x + 1);
                }
                Err(FaultInfo::PageFault) => self.interrupt(Interrupt::PageFault),
            }

            self.internal_state.gp_registers[0] += 10;

            if clock % 1000 == 0 {
                self.shared_state
                    .proc
                    .store(Arc::new(self.internal_state.clone()));
            }
            clock += 1;
        }
    }

    fn interrupt(&mut self, int: Interrupt) {
        todo!()
    }
}
