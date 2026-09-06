//! Command-line parsing for the streaming digest tool.

use std::path::PathBuf;

pub const DEFAULT_CHUNK: usize = 65_536;

pub const USAGE: &str = "usage: sha256s [--chunk BYTES] [--] [FILE ...]\n\nHash each FILE argument, or standard input when no file is given.\n\n  --chunk BYTES  read buffer size in bytes, defaults to 65536\n  -h, --help     print this message\n";

#[derive(Debug)]
pub struct Options {
    pub paths: Vec<PathBuf>,
    pub chunk: usize,
}

#[derive(Debug)]
pub enum Action {
    Help,
    Run(Options),
}

pub fn parse<I>(args: I) -> Result<Action, String>
where
    I: IntoIterator<Item = String>,
{
    let mut chunk = DEFAULT_CHUNK;
    let mut paths = Vec::new();
    let mut literal = false;
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        if literal {
            paths.push(PathBuf::from(arg));
            continue;
        }
        if arg == "-h" || arg == "--help" {
            return Ok(Action::Help);
        }
        if arg == "--chunk" {
            let value = args.next().ok_or("--chunk needs a value")?;
            chunk = parse_chunk(&value)?;
            continue;
        }
        if let Some(value) = arg.strip_prefix("--chunk=") {
            chunk = parse_chunk(value)?;
            continue;
        }
        if arg == "--" {
            literal = true;
            continue;
        }
        if arg.starts_with('-') && arg != "-" {
            return Err(format!("unknown option: {arg}"));
        }
        paths.push(PathBuf::from(arg));
    }

    Ok(Action::Run(Options { paths, chunk }))
}

fn parse_chunk(value: &str) -> Result<usize, String> {
    let size = value
        .parse::<usize>()
        .map_err(|_| format!("invalid chunk size: {value}"))?;
    if size == 0 {
        return Err("chunk size must be greater than zero".to_string());
    }
    Ok(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_args(args: &[&str]) -> Result<Action, String> {
        parse(args.iter().map(|value| value.to_string()))
    }

    #[test]
    fn default_chunk_is_64k() {
        match parse_args(&["export.csv"]).expect("parse") {
            Action::Run(options) => {
                assert_eq!(options.chunk, DEFAULT_CHUNK);
                assert_eq!(options.paths.len(), 1);
            }
            Action::Help => panic!("expected run action"),
        }
    }

    #[test]
    fn chunk_flag_overrides_default() {
        match parse_args(&["--chunk", "4096", "a.bin"]).expect("parse") {
            Action::Run(options) => assert_eq!(options.chunk, 4096),
            Action::Help => panic!("expected run action"),
        }
    }

    #[test]
    fn inline_chunk_value_is_accepted() {
        match parse_args(&["--chunk=1024"]).expect("parse") {
            Action::Run(options) => {
                assert_eq!(options.chunk, 1024);
                assert!(options.paths.is_empty());
            }
            Action::Help => panic!("expected run action"),
        }
    }

    #[test]
    fn zero_chunk_is_rejected() {
        assert!(parse_args(&["--chunk", "0"]).is_err());
    }

    #[test]
    fn help_short_circuits() {
        assert!(matches!(parse_args(&["-h"]), Ok(Action::Help)));
    }
}
