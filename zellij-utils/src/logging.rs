//! Zellij logging utility functions.

use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use flexi_logger::{Cleanup, Criterion, DeferredNow, FileSpec, Logger, Naming};
use log::{Level, Record};

use crate::consts::{ZELLIJ_TMP_DIR, ZELLIJ_TMP_LOG_DIR, ZELLIJ_TMP_LOG_FILE};
use crate::shared::set_permissions;

const LOG_MAX_BYTES: u64 = 1024 * 1024 * 16; // 16 MiB per log
const NEWLINE: &str = if cfg!(windows) { "\r\n" } else { "\n" };

fn highlight_level(level: Level) -> String {
    let color = match level {
        Level::Error => ansi_term::Color::Red,
        Level::Warn => ansi_term::Color::Yellow,
        Level::Info => ansi_term::Color::Green,
        Level::Debug => ansi_term::Color::Blue,
        Level::Trace => ansi_term::Color::Purple,
    };
    color.paint(format!("{:<6}", level)).to_string()
}

fn format_log_line(
    write: &mut dyn Write,
    now: &mut DeferredNow,
    record: &Record<'_>,
) -> io::Result<()> {
    let level = highlight_level(record.level());
    if record.target() == "zellij_server::logging_pipe" || record.target() == "wasmtime_wasi" {
        return write!(write, "{level} {} {NEWLINE}", record.args());
    }
    let module = record.module_path().unwrap_or(record.target());
    let current_thread = std::thread::current();
    let thread = current_thread.name().unwrap_or("");
    write!(
        write,
        "{level} |{module:<25.25}| {} [{thread:<10.15}] {}:{}: {} {NEWLINE}",
        now.format("%Y-%m-%d %H:%M:%S%.3f"),
        record.file().unwrap_or("?"),
        record.line().unwrap_or(0),
        record.args(),
    )
}

pub fn configure_logger() {
    atomic_create_dir(&*ZELLIJ_TMP_DIR).unwrap();
    atomic_create_dir(&*ZELLIJ_TMP_LOG_DIR).unwrap();
    atomic_create_file(&*ZELLIJ_TMP_LOG_FILE).unwrap();

    let file_spec = FileSpec::default()
        .directory(ZELLIJ_TMP_LOG_DIR.clone())
        .basename(crate::distribution::name())
        .suffix("log")
        .suppress_timestamp();

    let handle = Logger::try_with_str(
        "info, isahc=error, notify=error, wasmtime_wasi=warn, zellij_server::logging_pipe=trace",
    )
    .unwrap()
    .log_to_file(file_spec)
    .format(format_log_line)
    .rotate(
        Criterion::Size(LOG_MAX_BYTES),
        Naming::Numbers,
        Cleanup::KeepLogFiles(1),
    )
    .start()
    .unwrap();

    // The handle owns the file writer and shuts it down on drop; keep it alive
    // for the whole lifetime of the process (as log4rs's global logger did).
    std::mem::forget(handle);
    set_permissions(&*ZELLIJ_TMP_LOG_FILE, 0o600).unwrap();
}

pub fn atomic_create_file(file_name: &Path) -> io::Result<()> {
    let _ = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(file_name)?;
    set_permissions(file_name, 0o600)
}

pub fn atomic_create_dir(dir_name: &Path) -> io::Result<()> {
    let result = if let Err(e) = fs::create_dir(dir_name) {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            Ok(())
        } else {
            Err(e)
        }
    } else {
        Ok(())
    };
    if result.is_ok() {
        set_permissions(dir_name, 0o700)?;
    }
    result
}

pub fn debug_to_file(message: &[u8], terminal_id: i32) -> io::Result<()> {
    let mut path = PathBuf::new();
    path.push(&*ZELLIJ_TMP_LOG_DIR);
    path.push(format!(
        "{}-{}.log",
        crate::distribution::name(),
        terminal_id
    ));

    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&path)?;
    set_permissions(&path, 0o600)?;
    file.write_all(message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use log::Level;

    fn formatted_line(target: &str) -> String {
        let record = Record::builder()
            .args(format_args!("hello from test"))
            .level(Level::Info)
            .target(target)
            .module_path(Some("zellij_utils::logging"))
            .file(Some("logging.rs"))
            .line(Some(100))
            .build();
        let mut out = Vec::new();
        format_log_line(&mut out, &mut DeferredNow::new(), &record).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn formats_regular_and_plugin_log_lines() {
        let regular = formatted_line("zellij_utils::logging");
        assert!(regular.contains("INFO"), "{regular}");
        assert!(regular.contains("|zellij_utils::logging    |"), "{regular}");
        assert!(regular.contains('[') && regular.contains(']'), "{regular}");
        let date = regular.split('|').nth(2).unwrap_or("").trim();
        assert!(date.len() >= 10 && date.chars().next().unwrap_or(' ').is_ascii_digit(), "{regular}");
        assert!(regular.contains("logging.rs:100: hello from test"), "{regular}");

        let plugin = formatted_line("zellij_server::logging_pipe");
        assert!(plugin.contains("INFO"), "{plugin}");
        assert!(plugin.contains("hello from test"), "{plugin}");
        assert!(!plugin.contains("logging.rs:100"), "{plugin}");
    }
}
