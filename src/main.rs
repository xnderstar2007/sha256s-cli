//! Streaming digest entry point.

mod cli;
mod sha256;

use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::Path;
use std::process::ExitCode;

use cli::{Action, Options};
use sha256::Sha256;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match cli::parse(args) {
        Ok(Action::Help) => {
            print!("{}", cli::USAGE);
            ExitCode::SUCCESS
        }
        Ok(Action::Run(options)) => run(&options),
        Err(message) => {
            eprintln!("sha256s: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(options: &Options) -> ExitCode {
    if options.paths.is_empty() {
        let stdin = io::stdin();
        return match digest_reader(stdin.lock(), options.chunk) {
            Ok(hex) => {
                println!("{hex}  -");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("sha256s: <stdin>: {error}");
                ExitCode::from(1)
            }
        };
    }

    let mut status = ExitCode::SUCCESS;
    for path in &options.paths {
        match digest_file(path, options.chunk) {
            Ok(hex) => println!("{hex}  {}", path.display()),
            Err(error) => {
                eprintln!("sha256s: {}: {error}", path.display());
                status = ExitCode::from(1);
            }
        }
    }
    status
}

fn digest_file(path: &Path, chunk: usize) -> io::Result<String> {
    let file = File::open(path)?;
    digest_reader(BufReader::new(file), chunk)
}

fn digest_reader<R: Read>(mut reader: R, chunk: usize) -> io::Result<String> {
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; chunk];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.hex_digest())
}
