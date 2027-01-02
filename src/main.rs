#![forbid(unsafe_code)]

//! sigmaos-logsave — logsave(1)-compatible CLI.

use sigmaos_logsave::{run_logged, ComponentError, LogsaveOptions};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "logsave [OPTIONS] LOGFILE COMMAND [ARGS...]
Run COMMAND, save its output to LOGFILE and LOGFILE.typescript.

Options:
  -a            append to existing logs
  -v            verbose
  -h, --help    show this help
  -V, --version show version
";

fn main() -> ExitCode {
    let mut opts = LogsaveOptions::default();
    let mut pos = Vec::new();
    for a in env::args().skip(1) {
        match a.as_str() {
            "-a" => opts.append = true,
            "-v" => opts.verbose = true,
            "-h" | "--help" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("logsave 0.1.0 (SigmaOS)");
                return ExitCode::SUCCESS;
            }
            _ if a.starts_with('-') && pos.is_empty() => {
                // combined short opts before positional args
                let mut ok = true;
                for c in a[1..].chars() {
                    match c {
                        'a' => opts.append = true,
                        'v' => opts.verbose = true,
                        _ => ok = false,
                    }
                }
                if !ok {
                    eprintln!("logsave: invalid option: {a}");
                    return ExitCode::from(1);
                }
            }
            _ => pos.push(a),
        }
    }
    if pos.len() < 2 {
        eprint!("{USAGE}");
        return ExitCode::from(1);
    }
    let logfile = PathBuf::from(&pos[0]);
    let argv = pos[1..].to_vec();
    match run_logged(&opts, &logfile, &argv) {
        Ok(code) => ExitCode::from(code as u8),
        Err(ComponentError::Usage(m)) => {
            eprintln!("logsave: {m}");
            ExitCode::from(1)
        }
        Err(e) => {
            eprintln!("logsave: {e}");
            ExitCode::from(1)
        }
    }
}
