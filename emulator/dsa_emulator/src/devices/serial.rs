use crate::EmulatorHandle;
use crate::memory::PhysAddr;
use crate::processor::Interrupt;
use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender};

/// ## SERIAL LAYOUT: (from the perspective of code inside the ui)
/// - [base+0x00]: ser_out valid flag - set by kernel after writing a byte to serial
/// - [base+0x01]: ser_out byte       - data payload for ui to read
/// - [base+0x02]: ser_in valid flag  - set by ui after writing a byte to serial
/// - [base+0x03]: ser_in byte        - data payload for kernel to read
pub struct Serial {
    pub read_rx: Receiver<u8>,
    pub write_tx: Sender<u8>,
    pub read_buff: Vec<u8>,
    pub write_buff: String,
}

impl Serial {
    fn uart_io_thread(
        mut handle: EmulatorHandle,
        uart_base: PhysAddr,
        tx: Sender<u8>,
        rx: Receiver<u8>,
    ) {
        let mut write_buffer: VecDeque<u8> = VecDeque::new();

        loop {
            while let Ok(byte) = rx.try_recv() {
                write_buffer.push_back(byte);
            }

            // Kernel => ui: valid flag in byte 0, data in byte 1
            let ser_out_valid = handle.read_byte(uart_base + 0);
            if ser_out_valid == 0x01 {
                let ser_out = handle.read_byte(uart_base + 1);
                let _ = tx.send(ser_out);

                unsafe {
                    handle.write_byte(uart_base, 0x00); // clear the whole word
                }
            }


            // Emulator => kernel: valid flag in byte 2, data in byte 3
            if !write_buffer.is_empty() {
                let ser_in_valid = handle.read_byte(uart_base + 2);
                if ser_in_valid == 0x00 {
                    if let Some(byte) = write_buffer.pop_front() {

                        unsafe {
                            handle.write_byte(uart_base + 3, byte);
                            handle.write_byte(uart_base + 2, 0x01);
                        }

                        // Presumably dsa_emulator thread has shut down by this point.
                        if handle.interrupt(Interrupt::SerialIn).is_err() {
                            return;
                        }
                    }
                }

                std::thread::sleep(std::time::Duration::from_millis(2));
            }

            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    pub fn new(uart_base: PhysAddr, handle: EmulatorHandle) -> Self {
        let (read_tx, read_rx) = std::sync::mpsc::channel();
        let (write_tx, write_rx) = std::sync::mpsc::channel();
        let _ = std::thread::spawn(move || {
            Self::uart_io_thread(handle, uart_base, read_tx, write_rx)
        });

        Self {
            write_tx,
            read_rx,
            read_buff: Vec::new(),
            write_buff: String::new(),
        }
    }

    pub fn update(&mut self) {
        while let Ok(byte) = self.read_rx.try_recv() {
            self.read_buff.push(byte);
        }
    }
}