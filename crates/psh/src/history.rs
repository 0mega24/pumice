//! The history file that the interactive shells share.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::PathBuf;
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

    /// Save a command that repeats the last one (`ignore_dups` off).
    pub(crate) keep_dups: bool,

    /// Save a command that starts with a space (`ignore_space` off).
    pub(crate) keep_spaced: bool,

    /// Collapse runs of blanks outside quotes before saving (`reduce_blanks` on).
    pub(crate) reduce_blanks: bool,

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
        let dir = dir(sh);
        let ready = dir
            .as_ref()
            .is_some_and(|dir| DirBuilder::new().recursive(true).mode(0o700).create(dir).is_ok());
        let mut history = Self {
            path: dir.filter(|_| ready).map(|dir| dir.join("history")),
            sid: format!("{}-{}", sh.pid, unix_ms()),
            keep_dups: sh.history.keep_dups,
            keep_spaced: sh.history.keep_spaced,
            reduce_blanks: sh.history.reduce_blanks,
            ..Self::default()
        };
        // What this can not load, `sync` loads.
        _ = history.load(size(sh));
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

    /// Opens and locks the file, for each writer. While this waits, a session that compacts puts another
    /// file in its place, and what is written to the old one is lost: then this starts again. `None`: no
    /// file or no lock, or each of 100 tries met a new file; nothing is written then.
    fn locked(&self) -> Option<Flock<File>> {
        for _ in 0..100 {
            let file = Flock::lock(self.file()?, FlockArg::LockExclusive).ok()?;
            let named = fs::metadata(self.path.as_ref()?).ok().zip(file.metadata().ok());
            if named.is_some_and(|(a, b)| (a.dev(), a.ino()) == (b.dev(), b.ino())) {
                return Some(file);
            }
        }
        None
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
        if file.seek(SeekFrom::Start(self.offset)).is_err()
            || crate::sys::may_fail(|| file.read_to_end(&mut text)).is_err()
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
    /// a space or repeats the last one, unless the options keep those.
    pub(crate) fn add(&mut self, status: u8, took: Duration) {
        let text = std::mem::take(&mut self.pending);
        let cmd = text.trim_end_matches('\n');
        let spaced = !self.keep_spaced && cmd.starts_with(' ');
        let dup = !self.keep_dups && self.cmds.last().is_some_and(|c| c == cmd);
        if cmd.is_empty() || spaced || dup {
            return;
        }
        let cmd = if self.reduce_blanks { reduce_blanks(cmd) } else { cmd.to_owned() };
        self.cmds.push(cmd.clone());
        let cwd = std::env::current_dir().unwrap_or_default();
        let dur_ms = u64::try_from(took.as_millis()).unwrap_or(u64::MAX);
        let entry = json!({
            "cmd": cmd, "cwd": cwd.to_string_lossy(), "dur_ms": dur_ms, "exit": status, "sid": self.sid,
            "t": unix_ms(),
        });
        if let Some(mut file) = self.locked() {
            // A history that can not be written is not worth an error at each prompt.
            drop(writeln!(file, "{entry}"));
        }
    }

    /// Reads the last `size` entries. When the file has more, writes these to a new file and renames it
    /// over the old one. `None`: nothing is read.
    fn load(&mut self, size: usize) -> Option<()> {
        let (path, mut file) = (self.path.as_ref()?, self.locked()?);
        let mut ino = file.metadata().ok()?.ino();
        let mut text = Vec::new();
        crate::sys::may_fail(|| file.read_to_end(&mut text)).ok()?;
        let mut end = u64::try_from(text.len()).ok()?;
        // From the newest back, to one more than the file keeps.
        let lines = text.rsplit(|&b| b == b'\n');
        let mut entries: Vec<(&[u8], String)> = lines
            .filter_map(|line| Some((line, parse(line)?.0)))
            .take(size.saturating_add(1))
            .collect();
        if entries.len() > size {
            entries.truncate(size);
            let kept = entries.iter().rev().flat_map(|(line, _)| [*line, b"\n"]);
            let kept = kept.collect::<Vec<_>>().concat();
            let tmp = path.with_extension("tmp");
            let written = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .custom_flags(OFlag::O_NOFOLLOW.bits())
                .open(&tmp)
                .and_then(|mut new| new.write_all(&kept).and_then(|()| new.metadata()))
                .and_then(|new| fs::rename(&tmp, path).map(|()| (new.len(), new.ino())));
            if written.is_err() {
                drop(fs::remove_file(&tmp));
            }
            (end, ino) = written.ok()?;
        } else if !text.ends_with(b"\n") {
            // The last line is still being written.
            return None;
        }
        self.cmds = entries.into_iter().rev().map(|(_, cmd)| cmd).collect();
        (self.offset, self.ino) = (end, ino);
        Some(())
    }
}

/// The folder of the history file. Restricted mode has no history file.
fn dir(sh: &Shell) -> Option<PathBuf> {
    let data = sh.xdg_dir(b"XDG_DATA_HOME", ".local/share").filter(|_| !sh.options.restricted);
    data.map(|data| data.join("pumice"))
}

/// The rows of `history |> ...`: each entry of the file, oldest first. A line that is no entry
/// is left out; a missing file has no rows.
#[cfg(feature = "data")]
pub(crate) fn rows(sh: &Shell) -> Vec<Value> {
    let text =
        dir(sh).and_then(|dir| crate::sys::read_file(dir.join("history")).ok()).unwrap_or_default();
    let lines = text.split(|&b| b == b'\n');
    let entries = lines.filter_map(|line| serde_json::from_slice::<Value>(line).ok());
    // `when` is Unix seconds, as `modified` of `ls`.
    entries
        .filter(|entry| entry.get("cmd").is_some())
        .map(|entry| {
            let at = |key| entry.get(key).cloned().unwrap_or(Value::Null);
            let when = entry.get("t").and_then(Value::as_u64).map(|ms| ms / 1000);
            json!({
                "cmd": at("cmd"), "cwd": at("cwd"), "exit": at("exit"), "when": when,
                "ms": at("dur_ms"),
            })
        })
        .collect()
}

/// The entries that the file keeps: `HISTSIZE`.
pub(crate) fn size(sh: &Shell) -> usize {
    let size = sh.var(b"HISTSIZE").and_then(|n| std::str::from_utf8(n).ok()?.parse().ok());
    size.unwrap_or(DEFAULT_SIZE)
}

/// The command and the session of an entry; `None` for a line that is not an entry.
fn parse(line: &[u8]) -> Option<(String, String)> {
    if let Some(entry) = written(line) {
        return Some(entry);
    }
    let entry: Value = serde_json::from_slice(line).ok()?;
    let text = |key| entry.get(key)?.as_str().map(str::to_owned);
    Some((text("cmd")?, text("sid")?))
}

/// `parse` for a line in the form that `add` writes, without a map of all fields. `None`: another form.
fn written(line: &[u8]) -> Option<(String, String)> {
    let (cmd, rest) = string(line.strip_prefix(br#"{"cmd":"#)?)?;
    let (_, rest) = string(rest.strip_prefix(br#","cwd":"#)?)?;
    let rest = number(rest.strip_prefix(br#","dur_ms":"#)?)?;
    let rest = number(rest.strip_prefix(br#","exit":"#)?)?;
    let (sid, rest) = string(rest.strip_prefix(br#","sid":"#)?)?;
    (number(rest.strip_prefix(br#","t":"#)?)? == b"}").then_some((cmd, sid))
}

/// The JSON string at the start of `text`, and what follows it.
fn string(text: &[u8]) -> Option<(String, &[u8])> {
    let mut values = serde_json::Deserializer::from_slice(text).into_iter();
    let string = values.next()?.ok()?;
    Some((string, text.get(values.byte_offset()..)?))
}

/// What follows the number at the start of `text`: digits that fit a `u64`, with no zero before them.
fn number(text: &[u8]) -> Option<&[u8]> {
    let end = text.iter().position(|b| !b.is_ascii_digit())?;
    let (digits, rest) = text.split_at_checked(end)?;
    ((1..20).contains(&end) && (end == 1 || digits.first() != Some(&b'0'))).then_some(rest)
}

fn unix_ms() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    u64::try_from(since.as_millis()).unwrap_or(0)
}

/// Reads an old history file: the time in ms (0: none) and the text of each command.
type Parser = fn(&[u8]) -> Vec<(u64, String)>;

/// `psh history import zsh|bash|fish [file]`: appends the entries of an old history file to the
/// history, oldest first, with the session `import`. An entry that an earlier import wrote (same
/// time and text) is skipped, so a second run adds nothing. Gives the number of entries added.
pub(crate) fn import(sh: &Shell, args: &[Vec<u8>]) -> Result<usize, String> {
    let var = |name: &[u8]| sh.var(name).filter(|v| !v.is_empty());
    let home = var(b"HOME").map(|home| PathBuf::from(OsStr::from_bytes(home)));
    let (kind, given) = args.split_first().ok_or("usage: history import zsh|bash|fish [file]")?;
    let (parse, default): (Parser, _) = match std::str::from_utf8(kind).ok() {
        Some("zsh") => (zsh, home.map(|h| h.join(".zsh_history"))),
        Some("bash") => (bash, home.map(|h| h.join(".bash_history"))),
        Some("fish") => (
            fish,
            sh.xdg_dir(b"XDG_DATA_HOME", ".local/share").map(|d| d.join("fish/fish_history")),
        ),
        _ => return Err("usage: history import zsh|bash|fish [file]".into()),
    };
    let path = given
        .first()
        .map(|f| PathBuf::from(OsStr::from_bytes(f)))
        .or(default)
        .ok_or("no history file to read")?;
    let bytes = crate::sys::read_file(&path)
        .map_err(|e| format!("{}: {}", path.display(), crate::sys::error_text(&e)))?;
    let mut entries = parse(&bytes);
    // An entry with no time takes the time of the one before it.
    let mut last = 0;
    for (t, _) in &mut entries {
        if *t == 0 {
            *t = last;
        }
        last = *t;
    }
    entries.sort_by_key(|&(t, _)| t);
    let history = History { sid: "import".into(), ..History::open(sh) };
    let mut file = history.locked().ok_or("the history file can not be opened and locked")?;
    let mut old = String::new();
    file.read_to_string(&mut old).map_err(|e| e.to_string())?;
    let mut seen: HashSet<(u64, String)> = old
        .lines()
        .filter_map(|line| {
            let entry: Value = serde_json::from_str(line).ok()?;
            (entry.get("sid")? == "import").then_some(())?;
            Some((entry.get("t")?.as_u64()?, entry.get("cmd")?.as_str()?.to_owned()))
        })
        .collect();
    let mut added = 0;
    for (t, cmd) in entries {
        let entry = json!({"cmd": cmd, "cwd": "", "dur_ms": 0, "exit": 0, "sid": "import", "t": t});
        if seen.insert((t, cmd)) {
            writeln!(file, "{entry}").map_err(|e| e.to_string())?;
            added += 1;
        }
    }
    Ok(added)
}

/// The commands of a zsh history, with the time in ms. A line that ends in a backslash goes on with
/// the next one. The bytes that zsh escapes come back first.
fn zsh(bytes: &[u8]) -> Vec<(u64, String)> {
    let text = String::from_utf8_lossy(&unmeta(bytes)).into_owned();
    let mut entries = Vec::new();
    let mut open: Option<String> = None;
    for line in text.lines() {
        let line = open.take().map_or_else(|| line.to_owned(), |prev| format!("{prev}\n{line}"));
        if let Some(head) = line.strip_suffix('\\') {
            open = Some(head.to_owned());
            continue;
        }
        let timed = line.strip_prefix(": ").and_then(|rest| {
            let (head, cmd) = rest.split_once(';')?;
            Some((head.split_once(':')?.0.parse::<u64>().ok()?, cmd))
        });
        let (t, cmd) = timed.map_or((0, line.as_str()), |(t, cmd)| (t.saturating_mul(1000), cmd));
        entries.push((t, cmd.to_owned()));
    }
    entries.extend(open.map(|cmd| (0, cmd)));
    entries.retain(|(_, cmd)| !cmd.is_empty());
    entries
}

/// Undoes the escape of zsh: a byte of 0x83 or more is written as 0x83 and the byte with bit 5
/// flipped.
fn unmeta(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut iter = bytes.iter();
    while let Some(&b) = iter.next() {
        out.push(if b == 0x83 { iter.next().map_or(b, |n| n ^ 32) } else { b });
    }
    out
}

/// The commands of a bash history. A line `#<seconds>` gives the time of the command after it.
fn bash(bytes: &[u8]) -> Vec<(u64, String)> {
    let text = String::from_utf8_lossy(bytes);
    let mut t = 0;
    let mut entries = Vec::new();
    for line in text.lines().filter(|line| !line.is_empty()) {
        match line.strip_prefix('#').and_then(|n| n.parse::<u64>().ok()) {
            Some(seconds) => t = seconds.saturating_mul(1000),
            None => entries.push((std::mem::take(&mut t), line.to_owned())),
        }
    }
    entries
}

/// The commands of a fish history: `- cmd: <text>` with `\n` and `\\` escaped, then `when: <seconds>`.
fn fish(bytes: &[u8]) -> Vec<(u64, String)> {
    let text = String::from_utf8_lossy(bytes);
    let mut entries: Vec<(u64, String)> = Vec::new();
    for line in text.lines() {
        if let Some(cmd) = line.strip_prefix("- cmd: ") {
            let cmd = cmd.replace("\\\\", "\u{0}").replace("\\n", "\n").replace('\u{0}', "\\");
            entries.push((0, cmd));
        } else if let Some(seconds) = line.strip_prefix("  when: ")
            && let (Some(last), Ok(seconds)) = (entries.last_mut(), seconds.trim().parse::<u64>())
        {
            last.0 = seconds.saturating_mul(1000);
        }
    }
    entries.retain(|(_, cmd)| !cmd.is_empty());
    entries
}

/// `cmd` with each run of blanks outside quotes (and after no backslash) as one space, and no
/// blank at the start, as zsh `HIST_REDUCE_BLANKS`.
fn reduce_blanks(cmd: &str) -> String {
    let (mut out, mut quote, mut escaped, mut blank) = (String::new(), None, false, true);
    for c in cmd.chars() {
        if quote.is_none() && !escaped && matches!(c, ' ' | '\t') {
            if !blank {
                out.push(' ');
            }
            blank = true;
            continue;
        }
        blank = false;
        out.push(c);
        if escaped {
            escaped = false;
        } else if c == '\\' && quote != Some('\'') {
            escaped = true;
        } else if quote == Some(c) {
            quote = None;
        } else if quote.is_none() && matches!(c, '\'' | '"') {
            quote = Some(c);
        }
    }
    out
}

#[cfg(test)]
mod tests;
