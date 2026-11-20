//! Runs the own POSIX suite cases that psh passes: the `section/name` lines of
//! tests/posix/must-pass.txt. A case passes as in tests/posix/run.sh.

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use common::{PSH, TempDir};
use std::fmt::Write as _;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;

/// Runs one case; returns what differs from the recorded files.
fn run_case(suite: &Path, name: &str, path: &str) -> Option<String> {
    let base = suite.join(name);
    let dir = TempDir::new();
    let out = Command::new("timeout")
        .args(["-s", "KILL", "2", PSH])
        .arg(base.with_extension("sh"))
        .env("PATH", path)
        .current_dir(&dir.0)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("psh must start");
    let want_status = fs::read_to_string(base.with_extension("status")).expect("status file");
    let want_out = fs::read(base.with_extension("out")).expect("out file");
    let mut diff = String::new();
    // `timeout -s KILL` exits with 137 when it kills the case.
    if out.status.code() == Some(137) && want_status.trim() != "137" {
        diff += "\n  timed out after 2 s";
    } else if out.status.code().map(|c| c.to_string()) != Some(want_status.trim().to_owned()) {
        write!(diff, "\n  status: want {}, got {:?}", want_status.trim(), out.status)
            .expect("write to String");
    }
    if out.stdout != want_out {
        write!(
            diff,
            "\n  stdout: want {:?}, got {:?}",
            String::from_utf8_lossy(&want_out),
            String::from_utf8_lossy(&out.stdout)
        )
        .expect("write to String");
    }
    if base.with_extension("stderr").exists() && out.stderr.is_empty() {
        diff += "\n  stderr: want some text, got none";
    }
    (!diff.is_empty()).then_some(diff)
}

#[test]
fn the_must_pass_cases_pass() {
    let suite = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/posix");
    // A case that starts `sh` gets dash, so the result does not depend on the host.
    let host_path = std::env::var("PATH").expect("PATH is set");
    let dash = host_path
        .split(':')
        .map(|dir| Path::new(dir).join("dash"))
        .find(|dash| dash.exists())
        .expect("dash is in PATH");
    let bin = TempDir::new();
    symlink(dash, bin.0.join("sh")).expect("link sh");
    let path = format!("{}:{host_path}", bin.0.display());
    let list = fs::read_to_string(suite.join("must-pass.txt")).expect("must-pass.txt");
    let names: Vec<&str> =
        list.lines().filter(|name| !name.is_empty() && !name.starts_with('#')).collect();
    // Each case is a separate process, so the cases can run on all cores. One at a time, the
    // test does not stay inside its time budget while the other checks of `make check` run.
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let (suite, path) = (&suite, &path);
    let failures: Vec<String> = std::thread::scope(|scope| {
        // Every thread takes every n-th case: cases of one area stand together in the list, and a
        // change that makes them all wait for the time limit then costs it once, not once a case.
        let names = &names;
        let parts: Vec<_> = (0..threads)
            .map(|first| {
                scope.spawn(move || {
                    let part = names.iter().skip(first).step_by(threads);
                    let diffs = part.map(|name| (name, run_case(suite, name, path)));
                    diffs
                        .filter_map(|(name, diff)| Some(format!("{name}:{}", diff?)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        parts.into_iter().flat_map(|part| part.join().expect("a case thread panicked")).collect()
    });
    assert!(failures.is_empty(), "{} cases failed:\n{}", failures.len(), failures.join("\n"));
}
