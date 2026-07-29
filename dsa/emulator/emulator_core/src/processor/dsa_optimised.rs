use crate::config::{IoMap, MemoryMap};
use crate::memory::ram::MemoryBank;
use crate::processor::dsa_core::{DsaProcessor, ExecutionResult};
use crate::processor::interrupts::Interrupt;
use crate::processor::state::RunningState::{Halted, Paused, Running, Shutdown};
use crate::processor::state::{RunningState, SharedState};
use crate::{DsaError, DsaImplementation};
use common::prelude::{Instruction, Register};
use std::hint::unlikely;
use std::ops::AddAssign;
use std::sync::atomic::Ordering;
use std::sync::{Arc, mpsc};
use std::sync::mpsc::TryRecvError;
use std::thread;
use std::time::{Duration, Instant};

pub struct Emulator {
    core: DsaProcessor,

    shared_state: Arc<SharedState>,

    // Interrupts
    interrupts: mpsc::Receiver<Interrupt>,
    pending_fault: Option<Interrupt>,

    time: Instant,
}

impl DsaImplementation for Emulator {
    #[cold]
    fn boot(&mut self) -> Result<(), DsaError> {
        self.core.boot()
    }

    fn reset(&mut self) {
        self.core.reset();
    }

    fn run(&mut self) -> Result<(), DsaError> {
        // wait for UI to initialise.
        if self.shared_state.pause_requested.load(Ordering::Relaxed) {
            self.run_state_paused(Running)
        }

        self.boot()?;

        'emu: loop {
            // so that it always returns zero. this is more performance friendly than checking
            // for a zero register each access as it's branchless
            *self.core.mut_reg(Register::Zero) = 0;

            // IMPORTANT
            // do not change anything about this loop. it's fully optimised afaik.
            // Check for commands or hardware Interrupts every 32k cycles
            if unlikely(self.core.internal_state.clock & 0x7FFF == 0) {

                // Responsibility: keep the UI thread up to date periodically
                // Update UI thread (roughly every 512k cycles targeting 60 UPS)
                if unlikely(self.core.internal_state.clock & 0x7FFFF == 0) {
                    if self.shared_state.update_requested.load(Ordering::Relaxed) {
                        self.core.internal_state.time = self.time.elapsed();
                        self.share_state();

                        // Acknowledge update completed
                        self.shared_state.update_requested.store(false, Ordering::Relaxed);
                    }
                }

                // Transition: Paused
                if unlikely(self.shared_state.pause_requested.load(Ordering::Relaxed)) {
                    self.run_state_paused(Running);
                }

                // Responsibility: Handle interrupts
                match self.interrupts.try_recv() {
                    Ok(int) => self.core.interrupt(int),
                    Err(TryRecvError::Disconnected) => break 'emu,
                    Err(TryRecvError::Empty) => {}
                }
            }

            // Responsibility: run fetch-decode-execute cycle.
            let pc = self.core.reg(Register::Pcx);
            let instruction = self.core.mem_read_word(pc);
            //
            // if cfg!(debug_assertions) {
            //     println!(
            //         "Clock: {} Executing {:?} PCX: {}, reg: {:?}",
            //         self.core.internal_state.clock,
            //         Instruction(instruction),
            //         pc,
            //         self.core.internal_state.registers
            //     );
            //     thread::sleep(Duration::from_micros(10));
            // }

            *self.core.mut_reg(Register::Pcx) = self.core.reg(Register::Pcx).wrapping_add(4);

            match self.core.execute(Instruction(instruction)) {
                ExecutionResult::Continue => {},
                ExecutionResult::Halt => self.run_state_halted(Running),
                ExecutionResult::Interrupt(interrupt) => {
                    if cfg!(debug_assertions) {
                        println!("Interrupt: {:?}", interrupt);
                        println!("Interrupt while at address {:04X}", self.core.reg(Register::Pcx));
                    }

                    self.core.interrupt(interrupt);

                    if cfg!(debug_assertions) {
                        println!(
                            "Jumping to interrupt at address {:04X}",
                            self.core.reg(Register::Pcx)
                        );
                    }
                }
            }

            self.core.internal_state.clock += 1;
        }

        self.core.internal_state.running = Shutdown;
        Ok(())
    }

    fn apply_memory_map(&mut self, map: MemoryMap) {
        self.core.apply_memory_map(map)
    }

    fn apply_io_mapping(&mut self, map: IoMap) {
        self.core.apply_io_mapping(map)
    }

    fn get_io_map(&self) -> IoMap {
        self.core.get_io_map()
    }

    fn get_memory_handle(&mut self) -> &mut MemoryBank {
        self.core.memory_mut()
    }

    fn get_state_handle(&mut self) -> Arc<SharedState> {
        self.shared_state.clone()
    }
}

impl Emulator {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel::<Interrupt>();

        Self {
            core: DsaProcessor::new(),
            shared_state: Arc::new(SharedState::new(sender)),

            interrupts: receiver,
            pending_fault: None,

            time: Instant::now(),
        }
    }

    pub fn state_handle(&self) -> Arc<SharedState> {
        self.shared_state.clone()
    }

    #[cold]
    fn share_state(&mut self) {
        self.shared_state
            .proc
            .store(Arc::new(self.core.internal_state.clone()));
    }

    #[cold]
    pub fn run_state_halted(&mut self, prior: RunningState) {
        self.core.internal_state.running = Halted;

        // Responsibility: keep track of the time spent in the running state across multiple hlt/interrupt cycles
        self.core.internal_state.time += self.time.elapsed();

        loop {
            // Transition: interrupt received
            if let Ok(int) = self.interrupts.recv_timeout(Duration::from_millis(100)) {
                self.core.internal_state.running = Running;
                self.core.interrupt(int);
                break;
            }

            // Transition: pause signal received
            if self.shared_state.pause_requested.load(Ordering::Relaxed) {
                self.run_state_paused(Halted);
            }

            // Responsibility: update UI when requested
            if self.shared_state.update_requested.load(Ordering::Relaxed) == true {
                self.share_state();

                // Acknowledge update completed
                self.shared_state.update_requested.store(false, Ordering::Relaxed);
            }
        }

        // Responsibility: reset `private.time` on state exit
        self.time = Instant::now();
        self.core.internal_state.running = prior;
    }

    #[cold]
    pub fn run_state_paused(&mut self, prior: RunningState) {
        self.core.internal_state.running = Paused;

        // Responsibility: save the running-time since last pause state.
        self.core.internal_state.time = self.time.elapsed();
        self.share_state();

        loop {
            // Responsibility: update UI when requested
            if self.shared_state.update_requested.load(Ordering::Relaxed) == true {
                self.share_state();

                // Acknowledge update completed
                self.shared_state.update_requested.store(false, Ordering::Relaxed);
            }

            // Responsibility: reset when requested by the UI
            if self.shared_state.reset_requested.load(Ordering::Relaxed) == true {
                self.reset();
                self.shared_state.reset_requested.store(false, Ordering::Relaxed);
            }

            // Transition: run signal received
            if self.shared_state.pause_requested.load(Ordering::Relaxed) == false {
                break;
            }
        }

        // Responsibility: reset private.time, shared.time, shared.cycles on state exit
        self.time = Instant::now();
        self.core.internal_state.time = Duration::new(0, 0);
        self.core.internal_state.clock = 0;

        self.core.internal_state.running = prior;
    }
}