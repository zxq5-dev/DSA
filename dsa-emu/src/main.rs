use clap::Parser;
use dsa::{
    BulkAllocStore, Emulator, MemoryMap, SharedState,
    args::DsaArgs,
    io::display::{DisplayDevice, DisplayHandle},
};
use std::{sync::Arc, thread};

fn main() {
    let args = DsaArgs::parse();

    let mmap = args.get_memory_map();
    let iomap = args.get_io_map();

    let store = BulkAllocStore::new();
    let (display, handle) = DisplayDevice::new(80, 25);

    let mut emulator = Emulator::new(store)
        .with_device(display)
        .apply_memory_map(mmap)
        .apply_io_map(iomap)
        .unwrap();

    let state = emulator.state_handle();

    const STACK_SIZE: usize = 1024 * 1024 * 16;
    let runner = thread::Builder::new()
        .stack_size(STACK_SIZE)
        .spawn(move || emulator.run().unwrap())
        .unwrap();

    let observer = thread::spawn(|| observe(state, handle));

    runner.join().unwrap();
    observer.join().unwrap();
}

/// todo: remove this!
fn observe(state: Arc<SharedState>, handle: DisplayHandle) {
    loop {
        thread::sleep(std::time::Duration::from_millis(100));
        let state = state.proc.load();
        println!("GP Registers: {:?}", state.registers);

        if handle.is_dirty() {
            for line in handle.read_all().chunks(80) {
                for (i, byte) in line.iter().enumerate() {
                    print!("{}", *byte as char);
                }
                println!();
            }
        }
    }
}
