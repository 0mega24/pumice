//! The prompt: `PS1` and `PS2` (XCU 2.5.3), or the one of `psh.prompt` and the commands of its async
//! segments (0009, 0010).

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::time::Duration;

use psh_editor::Prompt;

use crate::builtin::trap;
use crate::exec::{exec_external, expand_var, program};
use crate::lua::{self, Ended, Outcome};
use crate::redir::high;
use crate::script::marks;
use crate::shell::{Flow, Shell};
use crate::sys::{self, Change, Group, Open, Waited};

/// The most output that a command of an async segment can have.
const LIMIT: usize = 64 * 1024;

/// The commands of the async segments.
#[derive(Debug, Default)]
pub(crate) struct Commands {
    /// The ones of the prompt of now.
    pub(crate) running: Vec<Command>,

    /// The ones that were told to end.
    ended: Vec<i32>,

    /// The history number of the line that is read.
    number: usize,
}

/// The command of an async segment. It leads a process group.
#[derive(Debug)]
pub(crate) struct Command {
    /// The number of the segment in the Lua state.
    segment: usize,
    name: String,
    pid: i32,

    /// The read end of the pipe on its standard output, and what came from it.
    pub(crate) pipe: File,
    out: Vec<u8>,
}

/// The prompt for the next line: `PS2` when `more`, else the one of `psh.prompt` or `PS1`, whichever
/// was set last. `editor` tells that the editor draws it.
pub(crate) fn next(sh: &mut Shell, more: bool, editor: bool) -> Result<Prompt, Flow> {
    if !sh.options.interactive {
        return Ok(Prompt::default());
    }
    if more {
        return Ok(Prompt { left: expand(sh, b"PS2"), ..Prompt::default() });
    }
    stop(sh);
    sh.prompt.number = sh.history.cmds.len() + 1;
    if sh.vars.get(&b"PS1"[..]).is_some_and(|ps1| ps1.lua) {
        let drawn = draw(sh, None, editor)?;
        if let Err(message) = &drawn {
            // A diagnostic that can not be written has nowhere else to go.
            drop(writeln!(io::stderr(), "{message}"));
        }
        // A Ctrl-C that stopped a segment.
        trap::run_pending(sh)?;
        if let Ok(prompt) = drawn {
            return Ok(prompt);
        }
    }
    Ok(ps1(sh, editor))
}

/// Takes what the command at `n` wrote. At the end of it, the prompt with the new text of its
/// segment, or the message of an error in it; the prompt of now is then `PS1`.
pub(crate) fn ready(sh: &mut Shell, n: usize) -> Result<Option<Result<Prompt, String>>, Flow> {
    let Some(command) = sh.prompt.running.get_mut(n) else { return Ok(None) };
    let mut buf = [0; 4096];
    match command.pipe.read(&mut buf) {
        Ok(len @ 1..) => {
            command.out.extend_from_slice(buf.get(..len).unwrap_or_default());
            if command.out.len() <= LIMIT {
                return Ok(None);
            }
            let name = &command.name;
            let message = format!("psh: prompt: {name}: more than {} KiB of output", LIMIT / 1024);
            fail(sh);
            return Ok(Some(Err(message)));
        }
        Err(err) if err.kind() == io::ErrorKind::Interrupted => return Ok(None),
        Ok(_) | Err(_) => {}
    }
    let ended = sh.prompt.running.remove(n);
    release(sh, &ended);
    let status = status(sh, ended.pid);
    draw(sh, Some((ended.segment, &ended.out, status)), true).map(Some)
}

/// The prompt of `psh.prompt`, or the message of an error in it; from then on the prompt is `PS1`.
fn draw(sh: &mut Shell, ended: Option<Ended<'_>>, editor: bool) -> Outcome<Prompt> {
    let status = sh.status;
    let result = lua::prompt(sh, ended);
    sh.status = status;
    let result = result?.map(|prompt| Prompt {
        left: marked(prompt.left, editor),
        transient: prompt.transient.map(|text| marked(text, editor)),
        ..prompt
    });
    if result.is_err() {
        fail(sh);
    }
    Ok(result)
}

/// From now on the prompt is `PS1`.
fn fail(sh: &mut Shell) {
    stop(sh);
    if let Some(ps1) = sh.vars.get_mut(&b"PS1"[..]) {
        ps1.lua = false;
    }
}

pub(crate) fn ps1(sh: &mut Shell, editor: bool) -> Prompt {
    let text = history_number(&expand(sh, b"PS1"), sh.prompt.number);
    Prompt { left: marked(text, editor), ..Prompt::default() }
}

fn expand(sh: &mut Shell, name: &[u8]) -> String {
    String::from_utf8_lossy(&expand_var(sh, name)).into_owned()
}

/// `text` and the mark of the place where the input starts (0009).
fn marked(text: String, editor: bool) -> String {
    if marks(editor) { text + "\x1b]133;B\x07" } else { text }
}

/// Replaces `!` in the expanded `PS1` with `number`, the history number of the command, and `!!`
/// with `!` (XCU 2.5.3).
fn history_number(prompt: &str, number: usize) -> String {
    let parts = prompt.split("!!").map(|part| part.replace('!', &number.to_string()));
    parts.collect::<Vec<_>>().join("!")
}

/// Starts `argv`, the command of the async segment `segment`, with its standard output on a pipe.
/// It has no terminal: no input, and its messages would go into the line that the user types.
pub(crate) fn start(sh: &mut Shell, segment: usize, argv: &[Vec<u8>]) -> io::Result<()> {
    let (read, write) = sys::pipe()?;
    let pipe = high(read.as_raw_fd())?;
    drop(read);
    let null = sys::open_file(b"/dev/null", Open::ReadWrite)?;
    let name = String::from_utf8_lossy(argv.first().map_or(b"", |name| name)).into_owned();
    let program = program(sh, argv);
    let child = sys::spawn(Some(Group { id: 0, tty: None }), || {
        trap::set_interactive(sh, false);
        let placed = sys::dup_to(null.as_raw_fd(), 0)
            .and_then(|()| sys::dup_to(write.as_raw_fd(), 1))
            .and_then(|()| sys::dup_to(null.as_raw_fd(), 2));
        if placed.is_err() { 126 } else { exec_external("", 0, &program) }
    })?;
    // A script can not name the descriptor.
    sh.saved_fds.push(pipe.as_raw_fd());
    let (pid, pipe) = (child.id(), pipe.into());
    sh.prompt.running.push(Command { segment, name, pid, pipe, out: Vec::new() });
    Ok(())
}

/// Ends the commands that run: a new prompt starts them again. One that did not end at the last call
/// is killed.
fn stop(sh: &mut Shell) {
    sh.prompt.ended.retain(|&pid| {
        let running = sys::wait_pid(pid, false, false) == Waited::Running;
        if running {
            drop(sys::kill(-pid, sys::SIGKILL));
        }
        running
    });
    for command in std::mem::take(&mut sh.prompt.running) {
        release(sh, &command);
        end(sh, command.pid);
    }
}

/// SIGTERM lets a command remove its lock files. A command that is reaped gets none: its number can
/// be the one of another process.
fn end(sh: &mut Shell, pid: i32) {
    if sys::wait_pid(pid, false, false) == Waited::Running {
        drop(sys::kill(-pid, sys::SIGTERM));
        sh.prompt.ended.push(pid);
    }
}

fn release(sh: &mut Shell, command: &Command) {
    sh.saved_fds.retain(|&fd| fd != command.pipe.as_raw_fd());
}

/// The exit status of the command `pid`, which closed its output. One that still runs after 100 ms
/// is ended, so that it does not hold the keys.
fn status(sh: &mut Shell, pid: i32) -> u8 {
    for _ in 0..100 {
        match sys::wait_pid(pid, false, false) {
            Waited::Changed(change) => return change.status(),
            Waited::NotChild => return 127,
            Waited::Running | Waited::Interrupted => std::thread::sleep(Duration::from_millis(1)),
        }
    }
    end(sh, pid);
    Change::Killed(sys::SIGTERM).status()
}
