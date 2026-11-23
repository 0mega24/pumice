//! The history file that the interactive shells share (0011).

use std::ffi::OsStr;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nix::fcntl::{Flock, FlockArg, OFlag};
use serde_json::{Value, json};

use crate::shell::Shell;

/// Entries that the file keeps when `HISTSIZE` is not set.
const DEFAULT_SIZE: usize = 10_000;

/// The commands of this session and of the others, and the file that holds them. With no file
/// (the default, and when it can not be opened) the commands live in memory only.
#[derive(Debug, Default)]
pub(crate) struct History {
    /// The commands, oldest first; the number of a command is its place here plus one.
    pub(crate) cmds: Vec<String>,

    /// The lines of the command that the shell reads, with their newlines.
    pub(crate) pending: String,

    path: Option<PathBuf>,

    /// Tells this session's entries from the others'.
    sid: String,

    /// Where the next read starts, and the inode of the file that it belongs to: a compaction
    /// by another session replaces the file.
    offset: u64,
    ino: u64,
}

impl History {
    /// Opens the history file of `$XDG_DATA_HOME/pumice/history`, `~/.local/share` by default,
    /// and keeps its last `HISTSIZE` entries.
    pub(crate) fn open(sh: &Shell) -> Self {
        let var = |name: &[u8]| sh.var(name).filter(|v| !v.is_empty());
        let data = var(b"XDG_DATA_HOME").map(|dir| PathBuf::from(OsStr::from_bytes(dir)));
        let data = data.or_else(|| {
            var(b"HOME").map(|home| Path::new(OsStr::from_bytes(home)).join(".local/share"))
        });
        let size = var(b"HISTSIZE")
            .and_then(|n| std::str::from_utf8(n).ok()?.parse().ok())
            .unwrap_or(DEFAULT_SIZE);
        let dir = data.map(|data| data.join("pumice"));
        let ready = dir
            .as_ref()
            .is_some_and(|dir| DirBuilder::new().recursive(true).mode(0o700).create(dir).is_ok());
        let mut history = Self {
            path: dir.filter(|_| ready).map(|dir| dir.join("history")),
            sid: format!("{}-{}", sh.pid, unix_ms()),
            ..Self::default()
        };
        history.compact(size);
        history.sync();
        history
    }

    /// Opens the file for append and read. It never follows a symlink and is created with mode
    /// 0600, so that it holds no command of another user.
    fn file(&self) -> Option<File> {
        OpenOptions::new()
            .read(true)
            .append(true)
            .create(true)
            .mode(0o600)
            .custom_flags(OFlag::O_NOFOLLOW.bits())
            .open(self.path.as_ref()?)
            .ok()
    }

    /// Adds the commands that other sessions wrote since the last call.
    pub(crate) fn sync(&mut self) {
        let Some(mut file) = self.file() else {
            return;
        };
        let Ok(meta) = file.metadata() else {
            return;
        };
        let reload = meta.ino() != self.ino || meta.len() < self.offset;
        if reload {
            self.cmds.clear();
            (self.offset, self.ino) = (0, meta.ino());
        }
        let mut text = Vec::new();
        if file.seek(SeekFrom::Start(self.offset)).is_err() || file.read_to_end(&mut text).is_err()
        {
            return;
        }
        // A last line with no newline is still being written.
        let end = text.iter().rposition(|&b| b == b'\n').map_or(0, |at| at + 1);
        self.offset += u64::try_from(end).unwrap_or(0);
        for line in text.get(..end).unwrap_or_default().split(|&b| b == b'\n') {
            // A bad line is skipped. The entries of this session are in `cmds` already.
            if let Some((cmd, sid)) = parse(line)
                && (reload || sid != self.sid)
            {
                self.cmds.push(cmd);
            }
        }
    }

    /// Saves the command in `pending`, which ended with `status`, unless it is empty, starts with
    /// a space or repeats the last one (`ignore_space`, `ignore_dups`).
    pub(crate) fn add(&mut self, status: u8, took: Duration) {
        let text = std::mem::take(&mut self.pending);
        let cmd = text.trim_end_matches('\n');
        if cmd.is_empty() || cmd.starts_with(' ') || self.cmds.last().is_some_and(|c| c == cmd) {
            return;
        }
        self.cmds.push(cmd.to_owned());
        let cwd = std::env::current_dir().unwrap_or_default();
        let dur_ms = u64::try_from(took.as_millis()).unwrap_or(u64::MAX);
        let entry = json!({
            "t": unix_ms(), "cmd": cmd, "cwd": cwd, "exit": status, "dur_ms": dur_ms,
            "sid": self.sid,
        });
        if let Some(file) = self.file()
            && let Ok(mut file) = Flock::lock(file, FlockArg::LockExclusive)
        {
            // A history that can not be written is not worth an error at each prompt.
            drop(writeln!(file, "{entry}"));
        }
    }

    /// Writes the last `size` entries to a new file and renames it over the old one.
    fn compact(&self, size: usize) {
        let (Some(path), Some(file)) = (&self.path, self.file()) else {
            return;
        };
        let Ok(mut file) = Flock::lock(file, FlockArg::LockExclusive) else {
            return;
        };
        let mut text = Vec::new();
        // Another session that compacts first leaves this file with no name.
        let current = fs::metadata(path).ok().zip(file.metadata().ok());
        if current.is_none_or(|(a, b)| a.ino() != b.ino()) || file.read_to_end(&mut text).is_err() {
            return;
        }
        let lines: Vec<&[u8]> =
            text.split(|&b| b == b'\n').filter(|line| parse(line).is_some()).collect();
        let Some(skip) = lines.len().checked_sub(size).filter(|&n| n > 0) else {
            return;
        };
        let keep = lines.get(skip..).unwrap_or_default();
        let tmp = path.with_extension("tmp");
        let written = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .custom_flags(OFlag::O_NOFOLLOW.bits())
            .open(&tmp)
            .and_then(|mut new| {
                keep.iter().try_for_each(|line| new.write_all(&[*line, b"\n"].concat()))
            })
            .and_then(|()| fs::rename(&tmp, path));
        if written.is_err() {
            drop(fs::remove_file(&tmp));
        }
    }
}

/// The command and the session of an entry; `None` for a line that is not an entry.
fn parse(line: &[u8]) -> Option<(String, String)> {
    let entry: Value = serde_json::from_slice(line).ok()?;
    let text = |key| entry.get(key)?.as_str().map(str::to_owned);
    Some((text("cmd")?, text("sid")?))
}

fn unix_ms() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    u64::try_from(since.as_millis()).unwrap_or(0)
}
