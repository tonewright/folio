// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! `folio.log`, in which a person can look up what went wrong. Its lines have the form of Overtone's log:
//!
//! ```text
//! 14:02:25:310        - ERROR view     could not show a model | code=damaged-model file=Game/A.uasset cause="no bones"
//! ```
//!
//! Nothing [private] is written, and nothing at all until [`start`] is called or if the file cannot be written.

use crate::fault::Failure;
use crate::lock::lock;
use crate::private::private;
use std::collections::HashSet;
use std::fmt::Display;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use time::OffsetDateTime;

const NAME: &str = "folio.log";
/// The log before this one.
const OLD: &str = "folio.old.log";
/// How large the log grows before a new one starts, in bytes.
const MOST: u64 = 1 << 20;

static LOG: Mutex<Option<Log>> = Mutex::new(None);

#[derive(Clone, Copy, Debug)]
pub enum Level {
    /// Something that a person asked for failed.
    Error,
    /// It was done, but without a part of it.
    Warn,
    Info,
}

struct Log {
    path: PathBuf,
    file: File,
    size: u64,
    /// The failures in this file since Folio started, each of which is written once.
    told: HashSet<String>,
}

/// Starts to write to the log in `folder`, after what earlier runs wrote.
pub fn start(folder: &Path) {
    let mut log = lock(&LOG);
    *log = Log::open(folder);
    if let Some(log) = &mut *log {
        let now = now();
        let (date, time) = (now.date(), format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second()));
        log.write(&format!("=== run started {date} {time} by folio {} ===", env!("CARGO_PKG_VERSION")));
    }
}

/// Returns where the log is, if there is one.
pub fn path() -> Option<PathBuf> {
    lock(&LOG).as_ref().map(|log| log.path.clone())
}

/// Notes that something was done. `subject` is one word.
pub fn info(subject: &str, text: &str, fields: &[(&str, &dyn Display)]) {
    let line = line(now(), Level::Info, subject, text, fields);
    if let Some(log) = &mut *lock(&LOG) {
        log.write(&line);
    }
}

/// Notes why something could not be done, with the path of the game's file that it was asked of.
pub fn failed(level: Level, subject: &str, text: &str, file: Option<&str>, failure: &Failure) {
    let mut fields: Vec<(&str, &dyn Display)> = vec![("code", &failure.code)];
    fields.extend(file.iter().map(|file| ("file", file as &dyn Display)));
    fields.extend(failure.cause.iter().map(|cause| ("cause", cause as &dyn Display)));
    let line = line(now(), level, subject, text, &fields);
    if let Some(log) = &mut *lock(&LOG) {
        log.write_once(&line);
    }
}

fn now() -> OffsetDateTime {
    OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc())
}

/// The characters that the time takes at the start of a line.
const CLOCK: usize = "00:00:00:000".len();

fn line(at: OffsetDateTime, level: Level, subject: &str, text: &str, fields: &[(&str, &dyn Display)]) -> String {
    let clock = format!("{:02}:{:02}:{:02}:{:03}", at.hour(), at.minute(), at.second(), at.millisecond());
    let level = match level {
        Level::Error => "ERROR",
        Level::Warn => "WARN",
        Level::Info => "INFO",
    };
    // The bar and the quotes are those of the form. The dash stands where Overtone has the number of a frame.
    let plain = |text: &str| private(text).replace('|', "/").replace('"', "'");
    let mut line = format!("{clock} {:>8} {level:<5} {subject:<8} {}", '-', plain(text));
    for (i, (name, value)) in fields.iter().enumerate() {
        let value = plain(&value.to_string());
        let quote = if value.is_empty() || value.contains(' ') { "\"" } else { "" };
        line += if i == 0 { " | " } else { " " };
        line += &format!("{name}={quote}{value}{quote}");
    }
    line
}

impl Log {
    fn open(folder: &Path) -> Option<Self> {
        fs::create_dir_all(folder).ok()?;
        let path = folder.join(NAME);
        let file = OpenOptions::new().append(true).create(true).open(&path).ok()?;
        let size = file.metadata().ok()?.len();
        Some(Self { path, file, size, told: HashSet::new() })
    }

    fn write_once(&mut self, line: &str) {
        // The same failure at another time is still the same.
        if self.told.insert(line[CLOCK..].to_owned()) {
            self.write(line);
        }
    }

    fn write(&mut self, line: &str) {
        if self.size > 0 && self.size + line.len() as u64 >= MOST {
            self.renew();
        }
        // One write, so that the lines of two running Folios do not mix.
        if self.file.write_all(format!("{line}\n").as_bytes()).is_ok() {
            self.size += line.len() as u64 + 1;
        }
    }

    /// Starts a new file, and keeps this one in the place of the one before it.
    fn renew(&mut self) {
        let folder = self.path.with_file_name("");
        if fs::rename(&self.path, folder.join(OLD)).is_ok() {
            if let Some(new) = Self::open(&folder) {
                *self = new;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fault::Fault;
    use time::macros::datetime;

    #[test]
    fn a_line_has_the_form_that_overtone_reads() {
        let at = datetime!(2026-12-29 14:02:25.31 UTC);
        let fields: [(&str, &dyn Display); 3] =
            [("code", &Fault::DamagedModel), ("file", &"a|b"), ("cause", &"\"no\" bones")];
        assert_eq!(
            line(at, Level::Error, "view", "could not show a model", &fields),
            "14:02:25:310        - ERROR view     could not show a model | code=damaged-model file=a/b cause=\"'no' bones\""
        );
        assert_eq!(line(at, Level::Info, "game", "closed", &[]), "14:02:25:310        - INFO  game     closed");
    }

    #[test]
    fn a_failure_is_written_once_and_a_full_log_is_kept_beside_the_new_one() {
        let folder = PathBuf::from(env!("OUT_DIR")).join("tests/log");
        let _ = fs::remove_dir_all(&folder);
        let mut log = Log::open(&folder).unwrap();
        for line in ["00:00:00:001 same", "00:00:00:002 same", "00:00:00:003 other"] {
            log.write_once(line);
        }
        let read = |name| fs::read_to_string(folder.join(name)).unwrap();
        assert_eq!(read(NAME), "00:00:00:001 same\n00:00:00:003 other\n");
        // Another run goes on where the last one ended.
        let mut log = Log::open(&folder).unwrap();
        log.write(&"x".repeat(MOST as usize - 100));
        log.write(&"y".repeat(100));
        assert_eq!(read(NAME), "y".repeat(100) + "\n");
        assert!(read(OLD).starts_with("00:00:00:001 same\n") && (read(OLD).len() as u64) < MOST);
    }
}
