use std::{sync::Arc, thread, time::Duration};

use crate::{
    memory::{
        FaultInfo, MemoryMap,
        mainstore::{MainStore, RandomAccessMemory},
        mmu::MMU,
    },
    processor::{
        interrupts::Interrupt,
        state::{ProcessorSnapshot, SharedState},
    },
};

pub struct Emulator<Mem: RandomAccessMemory> {
    internal_state: ProcessorSnapshot,
    shared_state: Arc<SharedState>,

    // memory
    mmu: MMU,
    mainstore: Mem,

    // optionals - not necessarily set on boot.
    memory_map: Option<MemoryMap>,
}

unsafe impl<Mem: RandomAccessMemory> Send for Emulator<Mem> {}
impl<Mem: RandomAccessMemory> Emulator<Mem> {
    pub fn new(mem: Mem) -> Self {
        Self {
            internal_state: ProcessorSnapshot::default(),
            shared_state: Arc::new(SharedState::new()),
            mmu: MMU::new(),
            mainstore: mem,
            memory_map: None,
        }
    }

    pub fn state_handle(&self) -> Arc<SharedState> {
        self.shared_state.clone()
    }

    pub fn mmu_mut(&mut self) -> &mut MMU {
        &mut self.mmu
    }

    pub fn memory_mut(&mut self) -> &mut impl RandomAccessMemory {
        &mut self.mainstore
    }

    pub fn apply_memory_map(&mut self, map: MemoryMap) -> &mut Self {
        map.apply(self);
        self.memory_map = Some(map);
        self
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
