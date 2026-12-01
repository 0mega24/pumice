//! The prompt: `PS1` and `PS2` (XCU 2.5.3), or the one of `psh.prompt` and the commands of its async
//! segments (0009, 0010).

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, RawFd};
use std::time::{Duration, Instant};

use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use psh_editor::Prompt;

use crate::builtin::{timings, trap};
use crate::exec::{exec_external, expand_var, program};
use crate::lua::{self, Ended};
use crate::redir::high;
use crate::script::marks;
use crate::shell::{Flow, Shell};
use crate::sys::{self, Group, Open, Waited};

/// The most output that a command of an async segment can have.
const LIMIT: usize = 64 * 1024;

/// How long a new prompt waits for its async segments before it shows their placeholders, so that a
/// fast command never shows one.
const FIRST: Duration = Duration::from_millis(30);

/// How long after SIGTERM a command gets SIGKILL.
const GRACE: Duration = Duration::from_millis(500);

/// The commands of the async segments, and the history number of the line that is read.
#[derive(Debug, Default)]
pub(crate) struct Commands {
    list: Vec<Command>,
    pub(crate) number: usize,
}

/// The command of an async segment, until its process group is empty.
#[derive(Debug)]
struct Command {
    /// The number of the segment in the Lua state.
    segment: usize,
    name: String,

    /// The leader of the group, and its exit status once it is reaped.
    pid: i32,
    status: Option<u8>,
    out: Vec<u8>,
    stage: Stage,
    started: Instant,
}

#[derive(Debug)]
enum Stage {
    /// The read end of the pipe on the standard output of the command.
    Reads(File),

    /// The output ended; the segment waits for the status.
    Waits(Instant),

    /// The segment has its text.
    Shown,

    /// The group got SIGTERM.
    Ends(Instant),
}

impl Command {
    const fn pipe(&self) -> Option<&File> {
        if let Stage::Reads(pipe) = &self.stage { Some(pipe) } else { None }
    }
}

impl Commands {
    /// The pipes that the wait for a key polls.
    pub(crate) fn sources(&self) -> Vec<BorrowedFd<'_>> {
        self.list.iter().filter_map(Command::pipe).map(AsFd::as_fd).collect()
    }

    /// Is `fd` one of the pipes? A script can not name it.
    pub(crate) fn holds(&self, fd: RawFd) -> bool {
        self.list.iter().filter_map(Command::pipe).any(|pipe| pipe.as_raw_fd() == fd)
    }

    /// The time to the next look at the commands that change with no pipe to tell it. Each wait is as
    /// long as all before it.
    pub(crate) fn pause(&self) -> Option<Duration> {
        let waits = self.list.iter().filter_map(|command| match command.stage {
            Stage::Waits(since) | Stage::Ends(since) => Some(since.elapsed()),
            Stage::Reads(_) | Stage::Shown => None,
        });
        Some(waits.min()?.clamp(Duration::from_millis(1), GRACE))
    }

    /// Reaps the leaders, kills the groups that had their time, and forgets the empty ones.
    fn check(&mut self) {
        self.list.retain_mut(|command| {
            if command.status.is_none() {
                command.status = match sys::wait_pid(command.pid, false, false) {
                    Waited::Changed(change) => Some(change.status()),
                    Waited::NotChild => Some(127),
                    Waited::Running | Waited::Interrupted => None,
                };
            }
            let number = match command.stage {
                Stage::Reads(_) | Stage::Waits(_) => return true,
                Stage::Ends(since) if since.elapsed() >= GRACE => sys::SIGKILL,
                Stage::Ends(_) | Stage::Shown => 0,
            };
            sys::kill(-command.pid, number).is_ok() || command.status.is_none()
        });
    }

    /// Sends SIGTERM to the groups, so that a command can remove its lock files.
    fn stop(&mut self) {
        // An empty group is forgotten first: its number can be the one of another group.
        self.check();
        for command in &mut self.list {
            if !matches!(command.stage, Stage::Ends(_)) {
                drop(sys::kill(-command.pid, sys::SIGTERM));
                command.stage = Stage::Ends(Instant::now());
            }
        }
    }

    /// Ends the groups at the end of the shell, which waits at most 100 ms for them.
    pub(crate) fn exit(&mut self) {
        self.stop();
        for _ in 0..100 {
            if self.list.is_empty() {
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
            self.check();
        }
        for command in &self.list {
            drop(sys::kill(-command.pid, sys::SIGKILL));
        }
    }
}

/// A prompt of `psh.prompt`, or the text of `PS1` or `PS2` when that is the prompt.
pub(crate) type Text = Result<Prompt, Vec<u8>>;

/// The prompt for the next line: `PS2` when `more`, else the one of `psh.prompt` or `PS1`, whichever
/// was set last.
pub(crate) fn next(sh: &mut Shell, more: bool) -> Result<Text, Flow> {
    if !sh.options.interactive {
        return Ok(Err(Vec::new()));
    }
    if more {
        return Ok(Err(expand_var(sh, b"PS2")));
    }
    sh.prompt.stop();
    let text = if is_lua(sh) {
        let drawn = draw(sh, None)?;
        let (text, message) = first(sh, drawn)?;
        if let Some(message) = message {
            // A diagnostic that can not be written has nowhere else to go.
            drop(writeln!(io::stderr(), "{message}"));
        }
        // A Ctrl-C that stopped a segment.
        trap::run_pending(sh)?;
        text
    } else {
        Err(ps1(sh))
    };
    timings::warn(sh);
    Ok(text)
}

/// Waits up to `FIRST` for the async commands to end, and gives the prompt with their texts. The keys
/// that come meanwhile stay in the terminal. Gives `drawn` when a command is slower.
fn first(
    sh: &mut Shell,
    mut drawn: (Text, Option<String>),
) -> Result<(Text, Option<String>), Flow> {
    let end = Instant::now() + FIRST;
    while drawn.1.is_none()
        && sh
            .prompt
            .list
            .iter()
            .any(|command| command.pipe().is_some() || matches!(command.stage, Stage::Waits(_)))
    {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        let pause = sh.prompt.pause().map_or(left, |pause| pause.min(left));
        let mut fds: Vec<_> =
            sh.prompt.sources().into_iter().map(|fd| PollFd::new(fd, PollFlags::POLLIN)).collect();
        // A signal ends the wait early; the loop looks again until the time is out.
        let _ = poll(&mut fds, PollTimeout::try_from(pause).unwrap_or(PollTimeout::MAX));
        let source = fds.iter().position(|fd| fd.revents().is_some_and(|ready| !ready.is_empty()));
        drop(fds);
        if let Some(next) = woke(sh, source, false)? {
            drawn = next;
        }
    }
    Ok(drawn)
}

/// What the editor draws for `text`. A prompt that is not a `PS2` has the mark of the place where the
/// input starts (0009).
pub(crate) fn shown(text: Text, more: bool) -> Prompt {
    let mut prompt = text.unwrap_or_else(|bytes| Prompt {
        left: String::from_utf8_lossy(&bytes).into_owned(),
        ..Prompt::default()
    });
    if !more && marks(true) {
        for left in std::iter::once(&mut prompt.left).chain(&mut prompt.transient) {
            left.push_str("\x1b]133;B\x07");
        }
    }
    prompt
}

/// Looks at the commands on a wake of the editor, and reads the pipe `source`. Gives the prompt when
/// the command of a segment ended, and the message of an error in it. A `PS2` (`more`) stays.
pub(crate) fn woke(
    sh: &mut Shell,
    source: Option<usize>,
    more: bool,
) -> Result<Option<(Text, Option<String>)>, Flow> {
    let mut sources = sh.prompt.list.iter_mut().filter(|command| command.pipe().is_some());
    if let Some(command) = source.and_then(|n| sources.nth(n)) {
        read(command);
        if command.out.len() > LIMIT {
            let name = &command.name;
            let message = format!("psh: prompt: {name}: more than {} KiB of output", LIMIT / 1024);
            return Ok(Some(settle(sh, Err(message))));
        }
    }
    sh.prompt.check();
    let ended = |command: &&mut Command| matches!(command.stage, Stage::Waits(_)) && !more;
    for command in sh.prompt.list.iter_mut().filter(ended) {
        if let Some(status) = command.status {
            command.stage = Stage::Shown;
            sh.timings.borrow_mut().replied(&command.name, command.started.elapsed());
            let (segment, out) = (command.segment, std::mem::take(&mut command.out));
            return draw(sh, Some((segment, &out, status))).map(Some);
        }
    }
    Ok(None)
}

fn read(command: &mut Command) {
    let Stage::Reads(pipe) = &mut command.stage else { return };
    let mut buf = [0; 4096];
    match pipe.read(&mut buf) {
        Ok(len @ 1..) => command.out.extend_from_slice(buf.get(..len).unwrap_or_default()),
        Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
        Ok(_) | Err(_) => command.stage = Stage::Waits(Instant::now()),
    }
}

/// Draws the prompt of `psh.prompt`.
fn draw(sh: &mut Shell, ended: Option<Ended<'_>>) -> Result<(Text, Option<String>), Flow> {
    let status = sh.status;
    let result = lua::prompt(sh, ended);
    sh.status = status;
    Ok(settle(sh, result?))
}

/// The prompt that `drawn` gives. After an error, or when a segment set `PS1`, it is `PS1` from now on.
fn settle(sh: &mut Shell, drawn: Result<Prompt, String>) -> (Text, Option<String>) {
    let message = match drawn {
        Ok(prompt) if is_lua(sh) => return (Ok(prompt), None),
        Ok(_) => None,
        Err(message) => Some(message),
    };
    sh.prompt.stop();
    if let Some(ps1) = sh.vars.get_mut(&b"PS1"[..]) {
        ps1.lua = false;
    }
    (Err(ps1(sh)), message)
}

fn is_lua(sh: &Shell) -> bool {
    sh.vars.get(&b"PS1"[..]).is_some_and(|ps1| ps1.lua)
}

/// `PS1`, expanded, with the history number for `!` and `!` for `!!` (XCU 2.5.3).
fn ps1(sh: &mut Shell) -> Vec<u8> {
    let prompt = expand_var(sh, b"PS1");
    let mut out = Vec::with_capacity(prompt.len());
    let mut bytes = prompt.into_iter().peekable();
    while let Some(byte) = bytes.next() {
        if byte != b'!' {
            out.push(byte);
        } else if bytes.next_if_eq(&b'!').is_some() {
            out.push(b'!');
        } else {
            out.extend(sh.prompt.number.to_string().bytes());
        }
    }
    out
}

/// Starts `argv`, the command of the async segment `segment`, with its standard output on a pipe.
/// It has no terminal: no input, and its messages would go into the line that the user types.
pub(crate) fn start(sh: &mut Shell, segment: usize, argv: &[Vec<u8>]) -> io::Result<()> {
    // High numbers: one of 0, 1 and 2 that is closed is not taken by these.
    let (read, write) = sys::pipe()?;
    let (read, write) = (high(read)?, high(write)?);
    let null = high(sys::open_file(b"/dev/null", Open::ReadWrite)?)?;
    let name = String::from_utf8_lossy(argv.first().map_or(b"", |name| name)).into_owned();
    let program = program(sh, argv);
    let read_raw = read.as_raw_fd();
    let child = sys::spawn(Some(Group { id: 0, tty: None }), || {
        // A script with no `#!` runs in this process, so these do not close at an exec.
        sys::close(read_raw);
        drop(std::mem::take(&mut sh.prompt));
        trap::set_interactive(sh, false);
        sys::unblock_signals();
        let placed = sys::dup_to(null.as_raw_fd(), 0)
            .and_then(|()| sys::move_fd(null, 2))
            .and_then(|()| sys::move_fd(write, 1));
        if placed.is_err() { 126 } else { exec_external("", 0, &program) }
    })?;
    let (pid, stage) = (child.id(), Stage::Reads(read.into()));
    let (status, out, started) = (None, Vec::new(), Instant::now());
    sh.prompt.list.push(Command { segment, name, pid, status, out, stage, started });
    Ok(())
}
