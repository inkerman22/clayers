use std::env;
use std::process;

use clayers::{format_entries, merge_layers};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn usage() -> &'static str {
    "Usage: clayers [OPTIONS] <BASE> <OVERLAY>...\n\nLayer key-value config files; later files override earlier keys.\n\nOptions:\n  -n, --count    print the number of effective keys\n  -h, --help     show this help\n  -V, --version  show version\n"
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Err((code, message)) = run(&args) {
        eprintln!("{}", message);
        process::exit(code);
    }
}

fn run(args: &[String]) -> Result<(), (i32, String)> {
    let mut count_only = false;
    let mut paths: Vec<&str> = Vec::new();
    for arg in args {
        match arg.as_str() {
            "-n" | "--count" => count_only = true,
            "-h" | "--help" => {
                print!("{}", usage());
                return Ok(());
            }
            "-V" | "--version" => {
                println!("clayers {}", VERSION);
                return Ok(());
            }
            value if value.starts_with('-') => {
                return Err((2, format!("error: unknown option {}", value)));
            }
            value => paths.push(value),
        }
    }
    if paths.is_empty() {
        eprint!("{}", usage());
        return Err((2, "error: at least one config file is required".to_string()));
    }
    let entries = merge_layers(&paths).map_err(|err| (err.exit_code(), format!("error: {}", err)))?;
    if count_only {
        println!("{}", entries.len());
    } else {
        let output = format_entries(&entries);
        if !output.is_empty() {
            println!("{}", output);
        }
    }
    Ok(())
}
