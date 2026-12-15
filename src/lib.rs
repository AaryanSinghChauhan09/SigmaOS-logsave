//! SigmaOS-logsave — logsave(1)-compatible command output logger.
//!
//! Runs a command, writes its stdout to `LOGFILE` and a typescript
//! copy (with a start-time header) to `LOGFILE.typescript`, like
//! e2fsprogs' logsave used by mke2fs/dumpe2fs progress output.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fs::OpenOptions;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

/// Errors raised by this component.
#[derive(Debug, thiserror::Error)]
pub enum ComponentError {
    /// I/O failure.
    #[error("{0}")]
    Io(#[from] io::Error),
    /// Command could not be spawned.
    #[error("cannot run command: {0}")]
    Spawn(String),
    /// Bad usage.
    #[error("{0}")]
    Usage(String),
}

/// Result alias.
pub type ComponentResult<T> = Result<T, ComponentError>;

/// logsave options.
#[derive(Debug, Clone, Default)]
pub struct LogsaveOptions {
    /// `-a`: append to existing log instead of truncating.
    pub append: bool,
    /// `-v`: verbose — print script progress to stderr.
    pub verbose: bool,
}

/// Typescript header written at the top of `LOGFILE.typescript`.
pub fn typescript_header(start_secs: u64) -> String {
    format!("Script started on {}\n", fmt_time(start_secs))
}

fn fmt_time(secs: u64) -> String {
    // RFC-3339-ish UTC without chrono: days→date algorithm.
    let days = secs / 86400;
    let sod = secs % 86400;
    let (h, m, s) = (sod / 3600, (sod % 3600) / 60, sod % 60);
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let yr = if mo <= 2 { y + 1 } else { y };
    format!("{yr:04}-{mo:02}-{d:02} {h:02}:{m:02}:{s:02} UTC")
}

/// Typescript path for a log file: `LOGFILE.typescript`.
pub fn typescript_path(logfile: &Path) -> PathBuf {
    let mut s = logfile.as_os_str().to_os_string();
    s.push(".typescript");
    PathBuf::from(s)
}

/// Run `argv` (already split), tee its stdout to logfile + typescript,
/// and return the child's exit status code.
pub fn run_logged(opts: &LogsaveOptions, logfile: &Path, argv: &[String]) -> ComponentResult<i32> {
    if argv.is_empty() {
        return Err(ComponentError::Usage("no command given".into()));
    }
    let start = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let mut log = OpenOptions::new()
        .create(true)
        .write(true)
        .append(opts.append)
        .truncate(!opts.append)
        .open(logfile)?;
    let mut ts = OpenOptions::new()
        .create(true)
        .write(true)
        .append(opts.append)
        .truncate(!opts.append)
        .open(typescript_path(logfile))?;

    if opts.append {
        let _ = writeln!(ts, "\n{}", typescript_header(start));
    } else {
        let _ = write!(ts, "{}", typescript_header(start));
    }

    let mut child = Command::new(&argv[0])
        .args(&argv[1..])
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| ComponentError::Spawn(e.to_string()))?;

    let mut buf = Vec::new();
    if let Some(mut so) = child.stdout.take() {
        so.read_to_end(&mut buf)?;
    }
    let status = child.wait()?;

    // Write captured output to both files, then echo to our stdout so
    // interactive callers still see progress.
    log.write_all(&buf)?;
    ts.write_all(&buf)?;
    let _ = io::stdout().write_all(&buf);
    let _ = io::stdout().flush();

    if opts.verbose {
        eprintln!(
            "logsave: wrote {} and {}",
            logfile.display(),
            typescript_path(logfile).display()
        );
    }
    Ok(status.code().unwrap_or(1))
}
