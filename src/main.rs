use clap::Parser;
use std::fs;
use std::path::PathBuf;

mod parser;

use parser::parse_input_text;

#[derive(Parser)]
struct Args {
  input: PathBuf,
}

fn main() {

    // Parse command line arguments
    let args = Args::parse();

    // Read the input file as big string
    let input_text = fs::read_to_string(&args.input).expect("Could not read input file");

    let blocks = parse_input_text(&input_text);

    for block in blocks {
        println!("--> Block: {:?},\n Lines: {:?}\n", block.block, block.lines);
    }
}
