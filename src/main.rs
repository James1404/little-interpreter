use std::io;

use clap::{Parser, Subcommand};
use little_interpreter::{compile_file, tests};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Tests,
    Compile { file: String },
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    match args.command {
        Some(Commands::Tests) => tests(),
        Some(Commands::Compile { file }) => compile_file(file),
        _ => Ok(()),
    }
}
