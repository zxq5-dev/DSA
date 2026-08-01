use std::fs;
use clap::Parser;
use disassembler::disassemble;
use dsa_formats::binary_dse::DseExecutable;
use std::fs::File;
use std::io::{Cursor, Write};
use std::path::PathBuf;

#[derive(Parser, Debug, Clone)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short = 'i')]
    pub input_path: PathBuf,
    #[arg(short = 'o')]
    pub output_path: PathBuf,
}

fn main() {
    let args = Args::parse();

    let Ok(contents) = fs::read(args.input_path) else {
        panic!("Failed to read the input file")
    };

    let Ok(exec) = DseExecutable::read(&mut Cursor::new(contents)) else {
        panic!("Failed to load the input file")
    };

    let result = disassemble(&exec);
    let _bytes_written = File::create(args.output_path).expect("Failed to create the output file")
        .write(result.to_string().as_bytes()).expect("Failed to write to output file");
}
