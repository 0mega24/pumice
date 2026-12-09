//! Runs the suite cases that psh passes: the `section/name` lines of `must-pass.txt` in tests/posix
//! (own), tests/l2 (Oils, split by split.awk into a scratch folder), tests/l3 (own, zsh) and
//! tests/compat (nvm, sdkman, conda, asdf, bash-completion). A case passes as in tests/posix/run.sh.

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use common::{PSH, TempDir};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs one case; returns what differs from the recorded files.
/// `tools` holds the `limit` program and an empty `home`, as in run.sh.
fn run_case(suite: &Path, name: &str, path: &str, tools: &Path) -> Option<String> {
    let base = suite.join(name);
    common::adopt_orphans();
    let dir = TempDir::new();
    // A case takes 1 s alone; the host can be loaded 10 times over. The compat cases start tools
    // such as nvm and conda.
    let limit = if suite.file_name() == Some("compat".as_ref()) { "15" } else { "10" };
    // The same rule as own-one.sh; tests/posix/limit.c says why it is not `timeout`.
    let out = Command::new("env")
        .arg("--default-signal=INT,QUIT")
        .arg(tools.join("limit"))
        .args([limit, PSH])
        .arg(base.with_extension("sh"))
        .env("PATH", path)
        .env("HOME", tools.join("home"))
        .env("SH", PSH)
        .env("TMP", &dir.0)
        .env("REPO_ROOT", oils_tests().parent().expect("spec is in a folder"))
        .current_dir(&dir.0)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("psh must start");
    let want_status = fs::read_to_string(base.with_extension("status")).expect("status file");
    let want_out = fs::read(base.with_extension("out")).expect("out file");
    let mut diff = String::new();
    if out.status.code() == Some(124) && want_status.trim() != "124" {
        write!(diff, "\n  timed out after {limit} s").expect("write to String");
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

fn oils_tests() -> PathBuf {
    std::env::var("PUMICE_OILS_TESTS").expect("the test checks PUMICE_OILS_TESTS first").into()
}

/// Gives the folder of the cases of the suite `dir`: the folder itself, or for the Oils suite the
/// scratch folder that holds the files of `names` split into cases.
fn case_folder(dir: &Path, names: &[&str], scratch: &TempDir) -> PathBuf {
    if dir.file_name() != Some("l2".as_ref()) {
        return dir.to_owned();
    }
    let files: BTreeSet<&str> = names.iter().filter_map(|name| name.split('/').next()).collect();
    for file in files {
        fs::create_dir(scratch.0.join(file)).expect("case folder");
        common::adopt_orphans();
        let status = Command::new("awk")
            .env("LC_ALL", "C")
            .arg("-v")
            .arg(format!("out={}", scratch.0.join(file).display()))
            .arg("-f")
            .arg(dir.join("split.awk"))
            .arg(oils_tests().join(format!("{file}.test.sh")))
            .status()
            .expect("awk must start");
        assert!(status.success(), "split.awk failed on {file}");
    }
    scratch.0.clone()
}

#[test]
fn the_must_pass_cases_pass() {
    if std::env::var_os("PUMICE_OILS_TESTS").is_none() {
        eprintln!("skipped: PUMICE_OILS_TESTS is not set");
        return;
    }
    for dir in ["posix", "l2", "l3", "compat"] {
        must_pass(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests").join(dir));
    }
}

fn must_pass(dir: &Path) {
    // A case that starts `sh` gets dash, so the result does not depend on the host.
    let host_path = std::env::var("PATH").expect("PATH is set");
    let dash = host_path
        .split(':')
        .map(|bin_dir| Path::new(bin_dir).join("dash"))
        .find(|dash| dash.exists())
        .expect("dash is in PATH");
    let bin = TempDir::new();
    symlink(dash, bin.0.join("sh")).expect("link sh");
    let tools = TempDir::new();
    fs::create_dir(tools.0.join("home")).expect("home folder");
    let cc = Command::new("cc")
        .arg("-o")
        .arg(tools.0.join("limit"))
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/posix/limit.c"))
        .status();
    assert!(cc.expect("cc must start").success(), "cc limit.c");
    let l2_bin = dir.with_file_name("l2").join("bin"); // the helper programs of the Oils cases
    let path = format!("{}:{}:{host_path}", bin.0.display(), l2_bin.display());
    let list = fs::read_to_string(dir.join("must-pass.txt")).expect("must-pass.txt");
    let names: Vec<&str> =
        list.lines().filter(|name| !name.is_empty() && !name.starts_with('#')).collect();
    let scratch = TempDir::new();
    let suite = case_folder(dir, &names, &scratch);
    // Each case is a separate process, so the cases can run on all cores. One at a time, the
    // test does not stay inside its time budget while the other checks of `make check` run.
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let (suite, path, tools) = (&suite, &path, &tools.0);
    let failures: Vec<String> = std::thread::scope(|scope| {
        // Every thread takes every n-th case: cases of one area stand together in the list, and a
        // change that makes them all wait for the time limit then costs it once, not once a case.
        let names = &names;
        let parts: Vec<_> = (0..threads)
            .map(|first| {
                scope.spawn(move || {
                    let part = names.iter().skip(first).step_by(threads);
                    let diffs = part.map(|name| (name, run_case(suite, name, path, tools)));
                    diffs
                        .filter_map(|(name, diff)| Some(format!("{name}:{}", diff?)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        parts.into_iter().flat_map(|part| part.join().expect("a case thread panicked")).collect()
    });
    assert!(
        failures.is_empty(),
        "{dir:?}: {} cases failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
