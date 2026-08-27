mod error;
mod parser;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

use crate::parser::minify;

const USAGE: &str = "usage: jmin <input.json> [--out <output.json>]";

fn main() {
    if let Err(message) = run() {
        eprintln!("jmin: {message}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let Some(input_path) = args.next() else {
        return Err(USAGE.to_string());
    };
    if input_path == "-h" || input_path == "--help" {
        println!("{USAGE}");
        return Ok(());
    }
    let mut out_path: Option<PathBuf> = None;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--out" => {
                let Some(path) = args.next() else {
                    return Err("--out requires a path".to_string());
                };
                out_path = Some(PathBuf::from(path));
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    let input = fs::read_to_string(&input_path)
        .map_err(|error| format!("cannot read {input_path}: {error}"))?;
    let minified = minify(&input).map_err(|error| error.to_string())?;
    match out_path {
        Some(path) => fs::write(&path, minified)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))?,
        None => println!("{minified}"),
    }
    Ok(())
}
