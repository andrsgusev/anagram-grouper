use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;

use anagram_grouper::{format_groups, group_words};

const USAGE: &str = "Usage: anagram <words.txt> [--min-group N]\n\nGroup words into anagram classes.\n\nOptions:\n  --min-group N  Keep groups with at least N words (default: 2)\n  -h, --help     Show this help\n  -V, --version  Show version";

#[derive(Debug, Clone, PartialEq, Eq)]
struct Options {
    input: PathBuf,
    min_group: usize,
}

fn parse_args<I>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = String>,
{
    let mut input: Option<PathBuf> = None;
    let mut min_group = 2usize;
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        if arg == "-h" || arg == "--help" {
            return Err("help".to_string());
        }
        if arg == "-V" || arg == "--version" {
            return Err("version".to_string());
        }
        if arg == "--min-group" {
            let value = iter
                .next()
                .ok_or_else(|| "missing value for --min-group".to_string())?;
            min_group = parse_min_group(&value)?;
            continue;
        }
        if let Some(value) = arg.strip_prefix("--min-group=") {
            min_group = parse_min_group(value)?;
            continue;
        }
        if arg.starts_with('-') {
            return Err(format!("unknown option: {arg}"));
        }
        if input.is_some() {
            return Err("expected exactly one input file".to_string());
        }
        input = Some(PathBuf::from(arg));
    }

    let input = input.ok_or_else(|| "missing input file".to_string())?;
    if min_group < 2 {
        return Err("--min-group must be at least 2".to_string());
    }
    Ok(Options { input, min_group })
}

fn parse_min_group(value: &str) -> Result<usize, String> {
    let parsed = value
        .parse::<usize>()
        .map_err(|_| format!("invalid --min-group value: {value}"))?;
    if parsed < 2 {
        return Err("--min-group must be at least 2".to_string());
    }
    Ok(parsed)
}

fn read_words(path: &Path) -> Result<Vec<String>, String> {
    let text = fs::read_to_string(path)
        .map_err(|err| format!("cannot read {}: {err}", path.display()))?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToOwned::to_owned)
        .collect())
}

fn run(options: &Options) -> Result<String, String> {
    let words = read_words(&options.input)?;
    let groups = group_words(words, options.min_group);
    Ok(format_groups(&groups))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(args) {
        Ok(options) => match run(&options) {
            Ok(output) => {
                let mut stdout = io::stdout().lock();
                if let Err(err) = stdout.write_all(output.as_bytes()) {
                    eprintln!("write error: {err}");
                    process::exit(1);
                }
            }
            Err(err) => {
                eprintln!("{err}");
                process::exit(1);
            }
        },
        Err(err) if err == "help" => {
            println!("{USAGE}");
        }
        Err(err) if err == "version" => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        }
        Err(err) => {
            eprintln!("{err}");
            eprintln!("{USAGE}");
            process::exit(2);
        }
    }
}
