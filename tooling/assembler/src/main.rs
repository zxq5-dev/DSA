use assembler::prelude::*;
use clap::{Parser, arg};
use std::{fs, path::PathBuf};
use std::io::Cursor;
use assembler::assembler::AssembleError;
use common::process::TraceableProcess;

#[derive(Parser, Debug, Clone)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short = 'i')]
    pub input_path: PathBuf,
    #[arg(short = 'o')]
    pub output_path: PathBuf,
}

fn main() {
    // Parse command line arguments
    let args = Args::parse();

    let assembler = Assembler::new(PathBuf::from(args.input_path));
    let result = assembler.run_sync().expect("assembler failed.");
    let mut buffer = Cursor::new(Vec::new());
    result.write(&mut buffer).unwrap();

    if let Err(e) = fs::write(args.output_path, buffer.into_inner()) {
        eprintln!("Failed to write to output file: {e}");
        std::process::exit(1);
    }
}
