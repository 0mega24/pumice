//! The row sources `ls`, `ps`, `history` and `env`: the names that start a `|>` pipeline.

use std::fs::{self, Metadata};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use nix::unistd::{SysconfVar, sysconf};
use serde_json::{Value, json};

use super::{Failure, usage};
use crate::shell::Shell;
use crate::{history, sys};

/// True for the name of a row source.
pub(crate) fn is_source(name: &[u8]) -> bool {
    matches!(name, b"ls" | b"ps" | b"history" | b"env")
}

/// The rows of the source `name`; `operands` are its words after the name.
pub(super) fn rows(sh: &Shell, name: &[u8], operands: &[Vec<u8>]) -> Result<Value, Failure> {
    let rows = match name {
        b"ls" => return ls(operands),
        b"ps" if operands.is_empty() => ps(),
        b"history" if operands.is_empty() => Ok(history::rows(sh)),
        b"env" if operands.is_empty() => Ok(env(sh)),
        _ => return Err(usage(&String::from_utf8_lossy(name))),
    };
    let name = String::from_utf8_lossy(name);
    rows.map(Value::Array).map_err(|err| (1, format!("{name}: {}", sys::error_text(&err))))
}

/// The folders that `ls` reads for `operands`, for the policy: none for a bad option.
pub(super) fn ls_paths(operands: &[Vec<u8>]) -> Vec<&[u8]> {
    let paths = operands.iter().map(Vec::as_slice).filter(|arg| !arg.starts_with(b"-"));
    let paths: Vec<_> = paths.collect();
    if paths.is_empty() { vec![b".".as_slice()] } else { paths }
}

fn ls(operands: &[Vec<u8>]) -> Result<Value, Failure> {
    let all = operands.iter().any(|arg| arg == b"-a");
    if operands.iter().any(|arg| arg.starts_with(b"-") && arg != b"-a") {
        return Err(usage("ls"));
    }
    let mut rows = Vec::new();
    for path in ls_paths(operands) {
        let shown = String::from_utf8_lossy(path);
        let failed = |err: std::io::Error| (1, format!("ls: {shown}: {}", sys::error_text(&err)));
        let path = Path::new(std::ffi::OsStr::from_bytes(path));
        let meta = fs::symlink_metadata(path).map_err(failed)?;
        // A link or a file is its own row; a link to a folder is not followed, as `ls -l` does.
        if !meta.is_dir() {
            rows.push(entry(&shown, &meta));
            continue;
        }
        let mut found = Vec::new();
        for item in fs::read_dir(path).map_err(failed)? {
            let item = item.map_err(failed)?;
            let name = item.file_name().to_string_lossy().into_owned();
            if all || !name.starts_with('.') {
                found.push((name, item.metadata().map_err(failed)?));
            }
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));
        rows.extend(found.iter().map(|(name, found)| entry(name, found)));
    }
    Ok(Value::Array(rows))
}

fn entry(name: &str, meta: &Metadata) -> Value {
    let kind = match meta.file_type() {
        t if t.is_dir() => "dir",
        t if t.is_file() => "file",
        t if t.is_symlink() => "link",
        _ => "other",
    };
    // `modified` is Unix seconds: the data layer has no date type.
    json!({
        "name": name, "type": kind, "size": meta.len(), "modified": meta.mtime(),
        "mode": mode_text(meta.mode()),
    })
}

/// `rwxr-xr-x` for the permission bits; the special bits are not shown.
fn mode_text(mode: u32) -> String {
    "rwxrwxrwx"
        .chars()
        .zip((0..9).rev())
        .map(|(letter, bit)| if mode >> bit & 1 == 1 { letter } else { '-' })
        .collect()
}

/// One row for each process, from `/proc`, by pid. A process that ends while it is read is left out.
fn ps() -> std::io::Result<Vec<Value>> {
    let value = |var, default| {
        sysconf(var).ok().flatten().and_then(|n| u32::try_from(n).ok()).unwrap_or(default)
    };
    let (ticks, page) = (value(SysconfVar::CLK_TCK, 100), value(SysconfVar::PAGE_SIZE, 4096));
    let mut pids: Vec<u32> = fs::read_dir("/proc")?
        .filter_map(|item| item.ok()?.file_name().to_str()?.parse().ok())
        .collect();
    pids.sort_unstable();
    Ok(pids.into_iter().filter_map(|pid| process(pid, ticks, page)).collect())
}

fn process(pid: u32, ticks: u32, page: u32) -> Option<Value> {
    let text = fs::read(format!("/proc/{pid}/stat")).ok()?;
    let text = String::from_utf8_lossy(&text);
    // The name sits in parentheses and can hold spaces and `)`: the last `)` ends it.
    let (head, tail) = text.rsplit_once(')')?;
    let name = head.split_once('(')?.1;
    // The fields from 3 (state) on: ppid is 4, utime 14, stime 15 and rss 24 (proc_pid_stat(5)).
    let fields: Vec<&str> = tail.split_whitespace().collect();
    let number = |at: usize| fields.get(at)?.parse::<u64>().ok();
    let total = u32::try_from(number(11)? + number(12)?).unwrap_or(u32::MAX);
    let cpu = f64::from(total) / f64::from(ticks);
    Some(json!({
        "pid": pid, "ppid": number(1)?, "name": name, "state": fields.first()?,
        "rss": number(21)? * u64::from(page), "cpu": cpu,
    }))
}

/// The exported variables of the shell, by name.
fn env(sh: &Shell) -> Vec<Value> {
    let entries = sh.environment();
    let mut vars: Vec<_> = entries
        .iter()
        .filter_map(|entry| entry.to_bytes().split(|&b| b == b'=').next().map(|name| (name, entry)))
        .map(|(name, entry)| {
            let value = entry.to_bytes().get(name.len() + 1..).unwrap_or_default();
            (
                String::from_utf8_lossy(name).into_owned(),
                String::from_utf8_lossy(value).into_owned(),
            )
        })
        .collect();
    vars.sort();
    vars.into_iter().map(|(name, value)| json!({"name": name, "value": value})).collect()
}
