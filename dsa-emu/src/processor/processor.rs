use std::{
    hint::unlikely,
    sync::{Arc, atomic::Ordering, mpsc},
    thread,
    time::Duration,
};

use crate::{
    common::instructions::{InstructionWord, Opcode, Reg},
    memory::{FaultInfo, MemoryMap, mmu::MMU, ram::RandomAccessMemory},
    processor::{interrupts::Interrupt, state::SharedState},
};

pub struct Emulator<Mem: RandomAccessMemory> {
    internal_state: ProcessorSnapshot,
    shared_state: Arc<SharedState>,
    interrupts: mpsc::Receiver<u8>,

    // memory
    mmu: MMU,
    mainstore: Mem,

    // optionals - not necessarily set on boot.
    memory_map: Option<MemoryMap>,
}

unsafe impl<Mem: RandomAccessMemory> Send for Emulator<Mem> {}
impl<Mem: RandomAccessMemory> Emulator<Mem> {
    pub fn new(mem: Mem) -> Self {
        let (sender, receiver) = mpsc::channel::<u8>();

        Self {
            interrupts: receiver,
            internal_state: ProcessorSnapshot::default(),
            shared_state: Arc::new(SharedState::new(sender)),
            mmu: MMU::new(),
            mainstore: mem,
            memory_map: None,
        }
    }

    pub fn state_handle(&self) -> Arc<SharedState> {
        self.shared_state.clone()
    }

    #[inline]
    pub fn mmu_mut(&mut self) -> &mut MMU {
        &mut self.mmu
    }

    #[inline]
    pub fn memory_mut(&mut self) -> &mut impl RandomAccessMemory {
        &mut self.mainstore
    }

    #[cold]
    pub fn apply_memory_map(&mut self, map: MemoryMap) -> &mut Self {
        map.apply(self);
        self.memory_map = Some(map);
        self
    }

    #[cold]
    fn boot(&mut self) {
        let regions = MemoryMap::default();
        // self.mmu.paging_enabled(true);
        MemoryMap::identity_map(&mut self.mmu, regions.regions.get(0).unwrap());

        self.internal_state.running = true;
    }

    #[cold]
    fn update(&mut self) {
        self.shared_state
            .proc
            .store(Arc::new(self.internal_state.clone()));
    }

    #[must_use]
    #[inline]
    pub fn reg(&self, reg: Reg) -> u32 {
        if reg as u8 == Reg::Zero as u8 {
            return 0;
        }
        debug_assert!((reg as usize) < ProcessorSnapshot::REG_COUNT);

        unsafe { *self.internal_state.registers.get_unchecked(reg as usize) }
    }

    #[inline]
    pub fn mut_reg(&mut self, reg: Reg) -> &mut u32 {
        debug_assert!((reg as usize) < ProcessorSnapshot::REG_COUNT);

        unsafe {
            self.internal_state
                .registers
                .get_unchecked_mut(reg as usize)
        }
    }

    #[inline]
    fn execute(&mut self, word: InstructionWord) {
        match Opcode::from_u8(word.opcode()) {
            // Nothing
            Some(Opcode::Nop) => {}

            // move
            Some(Opcode::Mov) => {
                *self.mut_reg(word.dest()) = self.reg(word.src1());
            }
            Some(Opcode::CMov) => {
                if self.reg(word.misc()) != 0 {
                    *self.mut_reg(word.dest()) = self.reg(word.src1());
                }
            }

            // load
            Some(Opcode::Ldbs) => todo!(),
            Some(Opcode::Ldhs) => todo!(),
            Some(Opcode::Ldb) => {
                *self.mut_reg(word.dest()) = u32::from(
                    self.mainstore
                        .read_byte(self.reg(word.src1()) + word.imm16() as u32),
                )
            }
            Some(Opcode::Ldh) => {
                *self.mut_reg(word.dest()) = u32::from(
                    self.mainstore
                        .read_word(self.reg(word.src1()) + word.imm16() as u32)
                        >> 16,
                )
            }
            Some(Opcode::Ldw) => {
                *self.mut_reg(word.dest()) = u32::from(
                    self.mainstore
                        .read_word(self.reg(word.src1()) + word.imm16() as u32),
                )
            }

            // store
            Some(Opcode::Stb) => {
                self.mainstore.write_byte(
                    self.reg(word.dest()) + word.imm16() as u32,
                    self.reg(word.src1()) as u8,
                );
            }
            Some(Opcode::Sth) => {
                self.mainstore.write_byte(
                    self.reg(word.dest()) + word.imm16() as u32,
                    (self.reg(word.src1()) as u16 >> 8) as u8,
                );
                self.mainstore.write_byte(
                    self.reg(word.dest()) + word.imm16() as u32 + 1,
                    self.reg(word.src1()) as u8,
                );
            }
            Some(Opcode::Stw) => {
                self.mainstore.write_word(
                    self.reg(word.dest()) + word.imm16() as u32,
                    self.reg(word.src1()),
                );
            }

            // load immediate
            Some(Opcode::Lli) => {
                *self.mut_reg(word.dest()) = word.imm16() as u32;
            }
            Some(Opcode::Lui) => {
                *self.mut_reg(word.dest()) = (word.imm16() as u32) << 16 & self.reg(word.dest());
            }

            // Comparison
            Some(Opcode::Ieq) => {
                *self.mut_reg(word.dest()) =
                    (self.reg(word.src1()) == self.reg(word.src2())) as u32;
            }
            Some(Opcode::Ine) => {
                *self.mut_reg(word.dest()) =
                    (self.reg(word.src1()) != self.reg(word.src2())) as u32;
            }
            Some(Opcode::Ilt) => {
                *self.mut_reg(word.dest()) = (self.reg(word.src1()) < self.reg(word.src2())) as u32;
            }
            Some(Opcode::Ile) => {
                *self.mut_reg(word.dest()) =
                    (self.reg(word.src1()) <= self.reg(word.src2())) as u32;
            }
            Some(Opcode::Igt) => {
                *self.mut_reg(word.dest()) = (self.reg(word.src1()) > self.reg(word.src2())) as u32;
            }
            Some(Opcode::Ige) => {
                *self.mut_reg(word.dest()) =
                    (self.reg(word.src1()) >= self.reg(word.src2())) as u32;
            }

            // Jump
            Some(Opcode::Jmp) => *self.mut_reg(Reg::Pcx) = self.reg(word.dest()),

            Some(Opcode::Jez) => {
                if self.reg(word.src1()) == 0 {
                    *self.mut_reg(Reg::Pcx) = self.reg(word.dest())
                }
            }
            Some(Opcode::Jnz) => {
                if self.reg(word.src1()) != 0 {
                    *self.mut_reg(Reg::Pcx) = self.reg(word.dest())
                }
            }
            Some(Opcode::Jnc) => todo!(),
            Some(Opcode::Jic) => todo!(),

            // Bitwise
            Some(Opcode::And) => {
                *self.mut_reg(word.dest()) = self.reg(word.src1()) & self.reg(word.src2());
            }
            Some(Opcode::Nand) => {
                *self.mut_reg(word.dest()) = !(self.reg(word.src1()) & self.reg(word.src2()));
            }
            Some(Opcode::Or) => {
                *self.mut_reg(word.dest()) = self.reg(word.src1()) | self.reg(word.src2());
            }
            Some(Opcode::Nor) => {
                *self.mut_reg(word.dest()) = !(self.reg(word.src1()) | self.reg(word.src2()));
            }
            Some(Opcode::Xor) => {
                *self.mut_reg(word.dest()) = self.reg(word.src1()) ^ self.reg(word.src2());
            }
            Some(Opcode::Xnor) => {
                *self.mut_reg(word.dest()) = !(self.reg(word.src1()) ^ self.reg(word.src2()));
            }
            Some(Opcode::Not) => {
                *self.mut_reg(word.dest()) = !self.reg(word.src1());
            }

            // Arithmetic
            Some(Opcode::Add) => {
                *self.mut_reg(word.dest()) = self.reg(word.src1()) + self.reg(word.src2());
            }

            Some(Opcode::Sub) => {
                *self.mut_reg(word.dest()) = self.reg(word.src1()) - self.reg(word.src2());
            }

            Some(Opcode::Shl) => {
                *self.mut_reg(word.dest()) =
                    self.reg(word.src1()) << (self.reg(word.src2()) + word.shamt() as u32);
            }

            Some(Opcode::Shr) => {
                *self.mut_reg(word.dest()) =
                    self.reg(word.src1()) >> (self.reg(word.src2()) + word.shamt() as u32);
            }

            Some(Opcode::Addi) => {
                *self.mut_reg(word.dest()) = self.reg(word.src1()) + word.imm16() as u32;
            }

            Some(Opcode::Subi) => {
                *self.mut_reg(word.dest()) = self.reg(word.src1()) - word.imm16() as u32;
            }

            Some(Opcode::Int) => {
                self.interrupt(Interrupt::Generic(word.shamt()));
            }
            Some(Opcode::Hlt) => self.internal_state.running = false,
            None => {}
        }
    }

    pub fn waiting(&mut self) {
        self.internal_state.running = false;

        // Wait for an interrupt or state update to continue.
        loop {
            // Check for interrupts.
            if let Ok(code) = self.interrupts.recv_timeout(Duration::from_millis(100)) {
                self.interrupt(Interrupt::Generic(code));
                break;
            }

            // UI requested a state update.
            if self.shared_state.update_req.load(Ordering::Relaxed) {
                self.update();
            }

            // If we've received a request to continue running.
            if self.shared_state.running.load(Ordering::Relaxed) {
                break;
            }
        }

        self.internal_state.running = true;
    }

    pub fn run(&mut self) {
        self.boot();

        loop {
            // Update UI thread (roughly every 512k cycles targeting UPS)
            if unlikely(self.internal_state.clock & 0x7FFFF == 0) {
                if self.shared_state.update_req.load(Ordering::Relaxed) {
                    self.update();
                }
            }

            // Check for commands or hardware Interrupts every 32k cycles
            if self.internal_state.clock % 0x7FFF == 0 {
                if self.shared_state.running.load(Ordering::Relaxed) == false {
                    self.waiting();
                }

                if let Ok(code) = self.interrupts.try_recv() {
                    self.interrupt(Interrupt::Generic(code));
                }
            }

            // let instruction = self.mmu.lookup(self.internal_state.reg(Reg::Pcx));
            let pc = self.reg(Reg::Pcx);
            let instruction = self.memory_mut().read_word(pc);
            self.execute(InstructionWord(instruction));

            // always increment clock.
            self.internal_state.clock += 1;
        }
    }

    fn interrupt(&mut self, int: Interrupt) {
        todo!()
    }
}

#[derive(Debug, Clone)]
pub struct ProcessorSnapshot {
    pub running: bool,
    pub clock: usize,
    pub registers: [u32; Self::REG_COUNT],
}

impl Default for ProcessorSnapshot {
    fn default() -> Self {
        Self {
            running: false,
            clock: 0,
            registers: [0; Self::REG_COUNT],
        }
    }
}

impl ProcessorSnapshot {
    const REG_COUNT: usize = 28;
}
