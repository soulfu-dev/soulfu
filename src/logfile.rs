// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

//! Writes LOGFILE.TXT.  Use the `log!` macro with `format!` style arguments.

use std::fs::File;
use std::io::Write;
use std::sync::Mutex;

struct Log {
    file: Option<File>,
    /// Errors waiting to be shown in the in-game message window (developer builds).
    errors: Vec<String>,
    /// TRUE after the first error, because the rest usually follow from that one.
    had_error: bool,
}

/// The name of the log file, which goes in the current folder.
pub const PATH: &str = "LOGFILE.TXT";

static LOG: Mutex<Log> = Mutex::new(Log { file: None, errors: Vec::new(), had_error: false });

#[macro_export]
macro_rules! log {
    ($($arg:tt)*) => { $crate::logfile::write(&format!($($arg)*)) };
}

/// Opens LOGFILE.TXT, replacing the previous one.
pub fn open_logfile() -> bool {
    let file = File::create(PATH).ok();
    let opened = file.is_some();
    LOG.lock().unwrap().file = file;
    write("INFO:   Log file started");
    opened
}

pub fn close_logfile() {
    write("INFO:   Log file closed");
    LOG.lock().unwrap().file = None;
}

pub fn write(text: &str) {
    let mut log = LOG.lock().unwrap();
    if let Some(file) = &mut log.file {
        let _ = writeln!(file, "{text}");
        if crate::DEVTOOL && text.starts_with('E') && !log.had_error {
            log.had_error = true;
            log.errors.push(text.chars().take(64).collect());
        }
    }
}

/// Errors logged since the last call.
pub fn take_errors() -> Vec<String> {
    std::mem::take(&mut LOG.lock().unwrap().errors)
}

/// Lets the next error be shown again.
pub fn reset_errors() {
    LOG.lock().unwrap().had_error = false;
}
