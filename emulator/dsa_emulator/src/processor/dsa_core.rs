use crate::DsaError;
use crate::config::{IoMap, MemoryMap, RegionType};
use crate::memory::mmu::MMU;
use crate::memory::ram::{MemoryBank, Page};
use crate::processor::interrupts::Interrupt;
use crate::processor::state::RunningState::Running;
use crate::processor::state::ProcessorSnapshot;
use common::isa::instructions::Opcode;
use common::prelude::{Instruction, Register};

#[derive(Copy, Clone, Debug)]
pub enum ExecutionResult {
    Continue,
    Halt,
    Interrupt(Interrupt),
}

pub struct DsaProcessor {
    pub internal_state: ProcessorSnapshot,

    pub(crate) mmu: MMU,
    pub(crate) mainstore: MemoryBank,

    mmio_region: Option<(u32, u32)>,
    memory_map: Option<MemoryMap>,
    __mmap_configured: bool,
}

impl DsaProcessor {
    pub fn reset(&mut self) {
        self.internal_state = ProcessorSnapshot::default();
        self.mmu = MMU::new();

        // deallocates the old memory
        self.mainstore.clear();
        self.mmio_region = None;
        self.memory_map = None;
        self.__mmap_configured = false;
    }

    pub fn new() -> Self {
        Self {
            internal_state: ProcessorSnapshot::default(),

            mmu: MMU::new(),
            mainstore: MemoryBank::new(),

            mmio_region: None,
            memory_map: None,
            __mmap_configured: false,
        }
    }

    #[inline]
    pub fn execute(&mut self, word: Instruction) -> ExecutionResult {
        // This needs to be unsafe as we're using word.xxxx_uc() functions for decoding which are unsafe
        // as they perform unchecked transmute operations (performance critical)
        unsafe {
            match Opcode::from_u8(word.opcode()) {
                // Nothing
                Some(Opcode::Nop) => {}

                // move
                Some(Opcode::Mov) => {
                    *self.mut_reg(word.dest_uc()) = self.reg(word.src1_uc());
                }
                Some(Opcode::CMov) => {
                    if self.reg(word.misc_uc()) != 0 {
                        *self.mut_reg(word.dest_uc()) = self.reg(word.src1_uc());
                    }
                }

                // load
                Some(Opcode::Ldbs) => return ExecutionResult::Interrupt(Interrupt::InvalidOpcode),
                Some(Opcode::Ldhs) => return ExecutionResult::Interrupt(Interrupt::InvalidOpcode),
                Some(Opcode::Ldb) => {
                    *self.mut_reg(word.dest_uc()) = u32::from(
                        self.mem_read_byte(self.reg(word.src1_uc()) + word.imm16() as u32),
                    )
                }
                Some(Opcode::Ldh) => {
                    let addr = self.reg(word.src1_uc()) + word.imm16() as u32;

                    let hi = self.mem_read_byte(addr) as u32;
                    let lo = self.mem_read_byte(addr + 1) as u32;
                    *self.mut_reg(word.dest_uc()) = (hi << 8) | lo;

                    // *self.mut_reg(word.dest_uc()) = u32::from(
                    //     self.mem_read_word(self.reg(word.src1_uc()) + word.imm16() as u32) >> 16,
                    // )
                }
                Some(Opcode::Ldw) => {
                    *self.mut_reg(word.dest_uc()) = u32::from(
                        self.mem_read_word(self.reg(word.src1_uc()) + word.imm16() as u32),
                    )
                }

                // store
                Some(Opcode::Stb) => {
                    self.mem_write_byte(
                        self.reg(word.dest_uc()) + word.imm16() as u32,
                        self.reg(word.src1_uc()) as u8,
                    );
                }
                Some(Opcode::Sth) => {
                    self.mem_write_byte(
                        self.reg(word.dest_uc()) + word.imm16() as u32,
                        (self.reg(word.src1_uc()) as u16 >> 8) as u8,
                    );
                    self.mem_write_byte(
                        self.reg(word.dest_uc()) + word.imm16() as u32 + 1,
                        self.reg(word.src1_uc()) as u8,
                    );
                }
                Some(Opcode::Stw) => {
                    self.mem_write_word(
                        self.reg(word.dest_uc()) + word.imm16() as u32,
                        self.reg(word.src1_uc()),
                    );
                }

                // load immediate
                Some(Opcode::Lli) => {
                    *self.mut_reg(word.dest_uc()) = word.imm16() as u32;
                }
                Some(Opcode::Lui) => {
                    *self.mut_reg(word.dest_uc()) =
                        (word.imm16() as u32) << 16 | self.reg(word.dest_uc());
                }

                // Comparison
                Some(Opcode::Ieq) => {
                    *self.mut_reg(word.dest_uc()) =
                        (self.reg(word.src1_uc()) == self.reg(word.src2_uc())) as u32;
                }
                Some(Opcode::Ine) => {
                    *self.mut_reg(word.dest_uc()) =
                        (self.reg(word.src1_uc()) != self.reg(word.src2_uc())) as u32;
                }
                Some(Opcode::Ilt) => {
                    *self.mut_reg(word.dest_uc()) =
                        (self.reg(word.src1_uc()) < self.reg(word.src2_uc())) as u32;
                }
                Some(Opcode::Ile) => {
                    *self.mut_reg(word.dest_uc()) =
                        (self.reg(word.src1_uc()) <= self.reg(word.src2_uc())) as u32;
                }
                Some(Opcode::Igt) => {
                    *self.mut_reg(word.dest_uc()) =
                        (self.reg(word.src1_uc()) > self.reg(word.src2_uc())) as u32;
                }
                Some(Opcode::Ige) => {
                    *self.mut_reg(word.dest_uc()) =
                        (self.reg(word.src1_uc()) >= self.reg(word.src2_uc())) as u32;
                }

                // Jump
                Some(Opcode::Jmp) => {
                    *self.mut_reg(Register::Pcx) = self.reg(word.dest_uc()) + word.imm16() as u32
                }

                Some(Opcode::Jez) => {
                    if self.reg(word.src1_uc()) == 0 {
                        *self.mut_reg(Register::Pcx) =
                            self.reg(word.dest_uc()) + word.imm16() as u32
                    }
                }
                Some(Opcode::Jnz) => {
                    if self.reg(word.src1_uc()) != 0 {
                        *self.mut_reg(Register::Pcx) =
                            self.reg(word.dest_uc()) + word.imm16() as u32
                    }
                }
                Some(Opcode::Jnc) => return ExecutionResult::Interrupt(Interrupt::InvalidOpcode),
                Some(Opcode::Jic) => return ExecutionResult::Interrupt(Interrupt::InvalidOpcode),
                // Bitwise
                Some(Opcode::And) => {
                    *self.mut_reg(word.dest_uc()) =
                        self.reg(word.src1_uc()) & self.reg(word.src2_uc());
                }
                Some(Opcode::Nand) => {
                    *self.mut_reg(word.dest_uc()) =
                        !(self.reg(word.src1_uc()) & self.reg(word.src2_uc()));
                }
                Some(Opcode::Or) => {
                    *self.mut_reg(word.dest_uc()) =
                        self.reg(word.src1_uc()) | self.reg(word.src2_uc());
                }
                Some(Opcode::Nor) => {
                    *self.mut_reg(word.dest_uc()) =
                        !(self.reg(word.src1_uc()) | self.reg(word.src2_uc()));
                }
                Some(Opcode::Xor) => {
                    *self.mut_reg(word.dest_uc()) =
                        self.reg(word.src1_uc()) ^ self.reg(word.src2_uc());
                }
                Some(Opcode::Xnor) => {
                    *self.mut_reg(word.dest_uc()) =
                        !(self.reg(word.src1_uc()) ^ self.reg(word.src2_uc()));
                }
                Some(Opcode::Not) => {
                    *self.mut_reg(word.dest_uc()) = !self.reg(word.src1_uc());
                }

                // Arithmetic
                Some(Opcode::Add) => {
                    *self.mut_reg(word.dest_uc()) =
                        self.reg(word.src1_uc()) + self.reg(word.src2_uc());
                }

                Some(Opcode::Sub) => {
                    *self.mut_reg(word.dest_uc()) =
                        self.reg(word.src1_uc()) - self.reg(word.src2_uc());
                }

                Some(Opcode::Shl) => {
                    *self.mut_reg(word.dest_uc()) = self.reg(word.src1_uc())
                        << (self.reg(word.src2_uc()) + word.shamt() as u32);
                }

                Some(Opcode::Shr) => {
                    *self.mut_reg(word.dest_uc()) = self.reg(word.src1_uc())
                        >> (self.reg(word.src2_uc()) + word.shamt() as u32);
                }

                Some(Opcode::Addi) => {
                    *self.mut_reg(word.dest_uc()) = self.reg(word.src1_uc()) + word.imm16() as u32;
                }

                Some(Opcode::Subi) => {
                    *self.mut_reg(word.dest_uc()) = self.reg(word.src1_uc()) - word.imm16() as u32;
                }

                // Utility
                Some(Opcode::Push) => {
                    self.push(word.src1_uc());
                }
                Some(Opcode::Pop) => {
                    self.pop(word.dest_uc());
                }

                // Function
                Some(Opcode::Call) => {
                    self.push(Register::Pcx);
                    *self.mut_reg(Register::Pcx) = self.reg(word.dest_uc()) + word.imm16() as u32
                }
                Some(Opcode::Ret) => {
                    self.pop(Register::Ret);
                    *self.mut_reg(Register::Pcx) = self.reg(Register::Ret);
                }
                Some(Opcode::IRet) => {
                    self.pop(Register::Ret);
                    *self.mut_reg(Register::Pcx) = self.reg(Register::Ret);

                    println!(
                        "Returning from interrupt to address {:04X}",
                        self.reg(Register::Pcx)
                    );
                }
                Some(Opcode::Int) => {
                    return ExecutionResult::Interrupt(Interrupt::Software(word.imm16() as u8));
                }
                Some(Opcode::Hlt) => return ExecutionResult::Halt,
                None => return ExecutionResult::Interrupt(Interrupt::InvalidOpcode),
            }
        };

        ExecutionResult::Continue
    }

    #[inline]
    pub fn interrupt(&mut self, int: Interrupt) {
        self.push(Register::Pcx);
        *self.mut_reg(Register::Pcx) =
            self.mem_read_word(self.reg(Register::Idr) + int.code() as u32 * 4);
    }

    #[must_use]
    #[inline]
    pub fn reg(&self, reg: Register) -> u32 {
        debug_assert!((reg as u8) < Register::COUNT);
        unsafe { *self.internal_state.registers.get_unchecked(reg as usize) }
    }

    #[inline]
    pub fn mut_reg(&mut self, reg: Register) -> &mut u32 {
        debug_assert!((reg as u8) < Register::COUNT);
        unsafe {
            self.internal_state
                .registers
                .get_unchecked_mut(reg as usize)
        }
    }

    #[inline]
    pub fn push(&mut self, reg: Register) {
        *self.mut_reg(Register::Spr) -= 4;
        self.mem_write_word(self.reg(Register::Spr), self.reg(reg));
    }

    #[inline]
    pub fn pop(&mut self, reg: Register) {
        *self.mut_reg(reg) = self.mem_read_word(self.reg(Register::Spr));
        *self.mut_reg(Register::Spr) += 4;
    }

    #[inline]
    pub fn mem_read_byte(&mut self, addr: u32) -> u8 {
        self.mainstore.read_byte(addr)
    }

    #[inline]
    pub fn mem_write_byte(&mut self, addr: u32, val: u8) {
        // TODO: how can we extract this method for debugging?
        // if addr == 0x40000 || addr == 0x40001 || addr == 0x40002 || addr == 0x40003 {
        //     if addr == 0x40001 || addr == 0x40003 {
        //         eprintln!("writing char {} to uart + {}", val as char, addr - 0x40000);
        //     }
        // }
        self.mainstore.write_byte(addr, val);
    }

    #[inline]
    pub fn mem_read_word(&mut self, addr: u32) -> u32 {
        self.mainstore.read_word(addr)
    }

    #[inline]
    pub fn mem_write_word(&mut self, addr: u32, val: u32) {
        self.mainstore.write_word(addr, val);
    }

    #[inline]
    pub fn mem_read_page(&mut self, addr: u32) -> &Page {
        self.mainstore.read_page(addr)
    }

    #[inline]
    pub fn mem_write_page(&mut self, addr: u32, val: &Page) {
        self.mainstore.write_page(addr, val);
    }

    #[inline]
    pub fn mmu_mut(&mut self) -> &mut MMU {
        &mut self.mmu
    }

    #[inline]
    pub fn memory_mut(&mut self) -> &mut MemoryBank {
        &mut self.mainstore
    }

    pub fn apply_memory_map(&mut self, map: MemoryMap) {
        self.mmio_region = map
            .regions
            .iter()
            .find(|r| matches!(r.region_type, RegionType::MMIO))
            .map(|r| (r.base, r.base + r.size));

        map.apply(self);
        self.memory_map = Some(map);
        self.__mmap_configured = true;
    }

    pub fn boot(&mut self) -> Result<(), DsaError> {
        // if !(self.__mmap_configured) {
        //     return Err(BootFailure("Emulator<Mem> not configured".to_string()));
        // }
        //
        // if let Some(map) = &self.memory_map {
        //     MemoryMap::identity_map(&mut self.mmu, map.regions.get(0).unwrap());
        // }

        self.internal_state.running = Running;
        Ok(())
    }

    pub fn apply_io_mapping(&mut self, map: IoMap) {
        todo!()
    }

    pub fn get_io_map(&self) -> IoMap {
        todo!()
    }
}

impl Drop for DsaProcessor {
    fn drop(&mut self) {
        // drop is only ever called once on an dsa_emulator instance, so we can be sure a double free will not happen.
        unsafe { self.mainstore.dealloc() }
    }
}
