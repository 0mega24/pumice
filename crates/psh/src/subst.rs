//! Command substitution (XCU 2.6.3).

use std::fs::File;
use std::io::Read;
use std::os::fd::AsRawFd;

use psh_syntax::Program;

use crate::builtin::trap;
use crate::exec::{is_lone_list, run_list};
use crate::script::run_text;
use crate::shell::{Flow, Shell, report};
use crate::sys;

/// Runs `program` in a child with its standard output on a pipe and gives that output without
/// its trailing newlines. `src` is the text that the spans of `program` point into. The status
/// of the child goes to `sh.subst_status`. With `again`, the child reads that text instead, so that
/// it gets the aliases of now.
pub(crate) fn output(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    (program, again): (&Program, Option<&str>),
) -> Result<Vec<u8>, Flow> {
    let (read, write) = sys::pipe().or_else(|err| fail(src, offset, "pipe", &err))?;
    let read_raw = read.as_raw_fd();
    let started = sys::spawn(|| {
        sys::close(read_raw);
        if let Err(err) = sys::move_fd(write, 1) {
            report(src, offset, format_args!("pipe: {}", sys::error_text(&err)));
            return 2;
        }
        trap::in_child(sh, |sh| match again {
            Some(text) => run_text(sh, text.to_owned()),
            None => {
                // One simple command is replaced by its program, so that its `$PPID` is the shell.
                sh.exec_last = matches!(program.commands.as_slice(), [list] if is_lone_list(list));
                program.commands.iter().try_fold(0, |_, list| run_list(sh, src, list))
            }
        })
    });
    let child = started.or_else(|err| fail(src, offset, "fork", &err))?;
    // The parent reads to the end before it waits: a child that fills the pipe would block.
    let mut bytes = Vec::new();
    let read_result = File::from(read).read_to_end(&mut bytes);
    let status = sys::wait(&child).or_else(|err| fail(src, offset, "wait", &err))?;
    read_result.or_else(|err| fail(src, offset, "read", &err))?;
    sh.subst_status = status;
    let end = bytes.iter().rposition(|&b| b != b'\n').map_or(0, |last| last + 1);
    bytes.truncate(end);
    Ok(bytes)
}

fn fail<T>(src: &str, offset: usize, what: &str, err: &std::io::Error) -> Result<T, Flow> {
    report(src, offset, format_args!("{what}: {}", sys::error_text(err)));
    Err(Flow::Exit(2))
}
