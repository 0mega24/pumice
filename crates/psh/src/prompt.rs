//! The prompt: `PS1` and `PS2` (XCU 2.5.3), or the one of `psh.prompt`, and the commands of its async
//! segments and of `psh.async`.

use std::fs::File;
use std::io::{self, Read, Seek, Write};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, RawFd};
use std::time::{Duration, Instant};

use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use psh_editor::{Prompt, RESET, is_sgr};

use crate::builtin::{timings, trap};
use crate::bytes::shown as visible;
use crate::exec::{exec_external, expand_var, program};
use crate::lua::{self, Ended};
use crate::promptfmt;
use crate::redir::{capture, high};
use crate::script::marks;
use crate::session;
use crate::shell::{Flow, Shell};
use crate::sys::{self, Disposition, GRACE, Group, Open, Waited};

/// The most output that a command of an async segment can have.
const LIMIT: usize = 64 * 1024;

/// How long a new prompt waits for its async segments before it shows their placeholders, so that a
/// fast command never shows one.
const FIRST: Duration = Duration::from_millis(30);

/// The commands of the async segments and of `psh.async`, and the history number of the line that
/// is read.
#[derive(Debug, Default)]
pub(crate) struct Commands {
    list: Vec<Command>,
    pub(crate) number: usize,

    /// A variable or the prompt was set from Lua, so the async segments can show something new.
    pub(crate) changed: bool,
}

/// The command of an async segment or of `psh.async`, until its process group is empty.
#[derive(Debug)]
struct Command {
    then: Then,

    /// The program of a segment; the place of a call of `psh.async`.
    name: String,

    /// The leader of the group, and its exit status once it is reaped.
    pid: i32,
    status: Option<u8>,
    out: Vec<u8>,
    stage: Stage,
    started: Instant,
}

/// What gets the output of a command.
#[derive(Debug)]
enum Then {
    /// The segment with this number in the Lua state.
    Segment(usize),

    /// The function of `psh.async`, with the file of the standard error.
    Call(File),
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

    const fn is_segment(&self) -> bool {
        matches!(self.then, Then::Segment(_))
    }

    /// Does a function of `psh.async` still wait for it?
    const fn calls(&self) -> bool {
        matches!(self.then, Then::Call(_))
            && matches!(self.stage, Stage::Reads(_) | Stage::Waits(_))
    }

    /// Sends SIGTERM to the group, so that the command can remove its lock files.
    fn end(&mut self) {
        if !matches!(self.stage, Stage::Ends(_)) {
            drop(sys::kill_group(self.pid, sys::SIGTERM));
            self.stage = Stage::Ends(Instant::now());
        }
    }
}

impl Commands {
    /// The pipes that the wait for a key polls.
    pub(crate) fn sources(&self) -> Vec<BorrowedFd<'_>> {
        self.list.iter().filter_map(Command::pipe).map(AsFd::as_fd).collect()
    }

    /// Is `fd` one of the pipes? A script can not name it.
    pub(crate) fn holds(&self, fd: RawFd) -> bool {
        let errors = self.list.iter().filter_map(|command| match &command.then {
            Then::Call(file) => Some(file),
            Then::Segment(_) => None,
        });
        self.list.iter().filter_map(Command::pipe).chain(errors).any(|file| file.as_raw_fd() == fd)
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
            sys::kill_group(command.pid, number).is_ok() || command.status.is_none()
        });
    }

    /// Sends `SIGKILL` to the ended commands that had their time, and reaps. Gives when a wait for
    /// another process must look again: while an ended command is left, and for the limit of the session.
    pub(crate) fn kill_due(&mut self) -> Option<Instant> {
        let soon = Instant::now() + Duration::from_millis(10);
        self.check();
        let due = self.list.iter().filter_map(|command| {
            if let Stage::Ends(since) = command.stage {
                Some((since + GRACE).max(soon))
            } else {
                None
            }
        });
        due.chain(session::look()).min()
    }

    /// Ends the commands that `which` names.
    fn stop(&mut self, which: impl Fn(&Command) -> bool) {
        // An empty group is forgotten first: its number can be the one of another group.
        self.check();
        self.list.iter_mut().filter(|command| which(command)).for_each(Command::end);
    }

    /// Ends all commands: the Lua state that has their functions goes away.
    pub(crate) fn reset(&mut self) {
        self.stop(|_| true);
    }

    /// Ends the groups at the end of the shell, which waits at most 100 ms for them.
    pub(crate) fn exit(&mut self) {
        self.stop(|_| true);
        for _ in 0..100 {
            if self.list.is_empty() {
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
            self.check();
        }
        for command in &self.list {
            drop(sys::kill_group(command.pid, sys::SIGKILL));
        }
    }
}

/// A prompt of `psh.prompt`, or the text of `PS1` or `PS2` when that is the prompt.
pub(crate) type Text = Result<Prompt, Vec<u8>>;

/// The prompt for the next line: `PS2` when `more`, else the one of `psh.prompt` or `PS1`, whichever
/// was set last.
pub(crate) fn next(sh: &mut Shell, more: bool) -> Result<Text, Flow> {
    if !sh.options.interactive {
        return Ok(Err(if sh.options.repl {
            crate::script::repl_prompt(more)
        } else {
            Vec::new()
        }));
    }
    if more {
        let ps2 = expand_var(sh, b"PS2");
        return Ok(Err(percent(sh, ps2)));
    }
    sh.prompt.stop(Command::is_segment);
    let drawn = if is_lua(sh) { draw(sh, None)? } else { (Err(ps1(sh)), None) };
    let (text, message) = first(sh, drawn)?;
    if let Some(message) = message {
        // A diagnostic that can not be written has nowhere else to go.
        drop(io::stderr().write_all(message.as_bytes()));
    }
    // A Ctrl-C that stopped a segment.
    trap::run_pending(sh)?;
    timings::warn(sh);
    Ok(text)
}

/// Waits up to `FIRST` for the commands that just started to end, and gives the prompt with their texts. The keys
/// that come meanwhile stay in the terminal. Gives `drawn` when a command is slower.
fn first(
    sh: &mut Shell,
    mut drawn: (Text, Option<String>),
) -> Result<(Text, Option<String>), Flow> {
    let end = Instant::now() + FIRST;
    while drawn.1.is_none()
        && sh.prompt.list.iter().any(|command| {
            command.started.elapsed() < FIRST
                && matches!(command.stage, Stage::Reads(_) | Stage::Waits(_))
        })
    {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        let pause = sh.prompt.pause().map_or(left, |pause| pause.min(left));
        let source = ready(&sh.prompt, pause);
        if let Some(next) = woke(sh, source, false, false)? {
            drawn = next;
        }
    }
    Ok(drawn)
}

/// Waits up to `pause` for output, and gives the number of a pipe that has some. A signal ends the
/// wait early.
fn ready(commands: &Commands, pause: Duration) -> Option<usize> {
    let mut fds: Vec<_> =
        commands.sources().into_iter().map(|fd| PollFd::new(fd, PollFlags::POLLIN)).collect();
    let _ = poll(&mut fds, PollTimeout::try_from(pause).unwrap_or(PollTimeout::MAX));
    fds.iter().position(|fd| fd.revents().is_some_and(|ready| !ready.is_empty()))
}

/// What the editor draws for `text`. A prompt that is not a `PS2` has the mark of the place where the
/// input starts.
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
/// a command ended, and the message of an error in it. A `PS2` (`more`) stays. With `held`, the
/// editor has the terminal, so what a function of `psh.async` writes is in the message too.
pub(crate) fn woke(
    sh: &mut Shell,
    source: Option<usize>,
    more: bool,
    held: bool,
) -> Result<Option<(Text, Option<String>)>, Flow> {
    if let Some((segment, message)) = source.and_then(|n| take(&mut sh.prompt, n)) {
        // Only the error of a segment turns the prompt of `psh.prompt` off.
        return Ok(Some(if segment {
            settle(sh, Err(message))
        } else {
            (redraw(sh, false)?.0, Some(lua::diagnostic(&message)))
        }));
    }
    sh.prompt.check();
    let ended = |c: &Command| matches!(c.stage, Stage::Waits(_)) && c.status.is_some() && !more;
    let Some(index) = sh.prompt.list.iter().position(ended) else { return Ok(None) };
    let Some(command) = sh.prompt.list.get_mut(index) else { return Ok(None) };
    if let Then::Segment(segment) = command.then {
        command.stage = Stage::Shown;
        sh.timings.borrow_mut().replied(&command.name, command.started.elapsed());
        let (out, status) = (std::mem::take(&mut command.out), command.status.unwrap_or_default());
        return draw(sh, Some((segment.cast_signed(), &out, status))).map(Some);
    }
    sh.prompt.changed = false;
    let written = if held {
        let mut result = Ok(());
        let outputs = capture(sh, None, |sh| {
            result = call(sh, index);
            Ok(0)
        });
        result?;
        // With no file for the output, the function runs at the next look.
        let text = outputs.map(|(_, both)| String::from_utf8_lossy(&both.concat()).into_owned());
        text.ok()
            .map(|text| text.trim_end().to_owned())
            .filter(|text| !text.is_empty())
            .map(|text| text + "\n")
    } else {
        call(sh, index)?;
        None
    };
    let changed = std::mem::take(&mut sh.prompt.changed);
    let (text, message) = redraw(sh, changed)?;
    Ok(Some((text, written.or(message))))
}

/// Draws the prompt again. The commands of the async segments start again when a variable `changed`.
fn redraw(sh: &mut Shell, changed: bool) -> Result<(Text, Option<String>), Flow> {
    if !is_lua(sh) {
        return Ok((Err(ps1(sh)), None));
    }
    if changed {
        sh.prompt.stop(Command::is_segment);
    }
    draw(sh, (!changed).then_some((-1, b"", 0)))
}

/// Reads the pipe `source`. A command with too much output ends: gives whether it is the one of a
/// segment, and the message.
fn take(commands: &mut Commands, source: usize) -> Option<(bool, String)> {
    let mut sources = commands.list.iter_mut().filter(|command| command.pipe().is_some());
    let command = sources.nth(source)?;
    read(command);
    if command.out.len() <= LIMIT {
        return None;
    }
    let head = if command.is_segment() { "prompt" } else { "async" };
    let (name, most) = (&command.name, LIMIT / 1024);
    let message = format!("psh: {head}: {name}: more than {most} KiB of output");
    command.end();
    Some((command.is_segment(), message))
}

/// Runs the function of the command of `psh.async` at `index`, which ended.
fn call(sh: &mut Shell, index: usize) -> Result<(), Flow> {
    let Some(command) = sh.prompt.list.get_mut(index) else { return Ok(()) };
    command.stage = Stage::Shown;
    let Then::Call(file) = &mut command.then else { return Ok(()) };
    let mut err = Vec::new();
    // What can not be read is left out.
    drop(
        file.rewind().and_then(|()| {
            file.take(u64::try_from(LIMIT).unwrap_or(u64::MAX)).read_to_end(&mut err)
        }),
    );
    sh.timings.borrow_mut().replied(&command.name, command.started.elapsed());
    let (place, out) = (command.name.clone(), std::mem::take(&mut command.out));
    let status = command.status.unwrap_or_default();
    lua::done(sh, &place, &out, status, &err)
}

/// Waits, before a command of the prompt runs, for each command of `psh.async` that runs now, and
/// calls its function. One that still runs at its time limit is ended.
pub(crate) fn wait(sh: &mut Shell) -> Result<(), Flow> {
    let waited: Vec<i32> = sh
        .prompt
        .list
        .iter()
        .filter(|command| command.calls())
        .map(|command| command.pid)
        .collect();
    let since = Instant::now();
    loop {
        sh.prompt.check();
        let due = |c: &Command| c.calls() && waited.contains(&c.pid);
        let ended =
            |c: &Command| due(c) && c.status.is_some() && matches!(c.stage, Stage::Waits(_));
        if let Some(index) = sh.prompt.list.iter().position(ended) {
            call(sh, index)?;
            continue;
        }
        if !sh.prompt.list.iter().any(due) {
            return Ok(());
        }
        let moment = sh.prompt.pause().unwrap_or(GRACE).min(Duration::from_millis(10));
        let source = ready(&sh.prompt, moment);
        if let Some((_, message)) = source.and_then(|n| take(&mut sh.prompt, n)) {
            lua::warn(&message);
        }
        // Output that is there is read first, but output with no end does not hold the line.
        if source.is_none() || since.elapsed() >= sys::HOOK_LIMIT {
            let late = |c: &&mut Command| due(c) && c.started.elapsed() >= sys::HOOK_LIMIT;
            for command in sh.prompt.list.iter_mut().filter(late) {
                let (name, most) = (&command.name, sys::HOOK_LIMIT.as_secs());
                drop(writeln!(io::stderr(), "psh: async {name} took over {most} s: ended"));
                command.end();
            }
        }
        // Ctrl-C ends the wait and drops the line.
        trap::run_pending(sh)?;
    }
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
    let clean = |text: String| String::from_utf8_lossy(&filter(sh, text.into_bytes())).into_owned();
    let result = result?.map(|Prompt { left, right, transient }| Prompt {
        left: clean(left),
        right: clean(right),
        transient: transient.map(clean),
    });
    Ok(settle(sh, result))
}

/// The prompt that `drawn` gives. After an error, or when a segment set `PS1`, it is `PS1` from now on.
fn settle(sh: &mut Shell, drawn: Result<Prompt, String>) -> (Text, Option<String>) {
    let message = match drawn {
        Ok(prompt) if is_lua(sh) => return (Ok(prompt), None),
        Ok(_) => None,
        Err(message) => Some(lua::diagnostic(&message)),
    };
    sh.prompt.stop(Command::is_segment);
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
    percent(sh, out)
}

/// The finished text of a prompt or of `PS4` as the terminal gets it. While the name of the current
/// folder, `PWD`, `OLDPWD` or a folder of the stack has a control character, only newlines and colors of
/// `text` stay, with a reset at the end, and the other controls are visible: nothing tells the text of the user from a name that a program, a slice
/// or a hook put there. The marks of readline (0x01, 0x02) take no column, so they go.
pub(crate) fn filter(sh: &Shell, text: Vec<u8>) -> Vec<u8> {
    let folder = sys::cwd();
    let names = [folder.as_deref(), sh.var(b"PWD"), sh.var(b"OLDPWD")].into_iter().flatten();
    if !names.chain(sh.dirstack.iter().map(Vec::as_slice)).any(|name| visible(name, "") != name) {
        return text;
    }
    let text: Vec<u8> = text.into_iter().filter(|b| !matches!(b, 1 | 2)).collect();
    let mut parts = text.split(|&b| b == 0x1b);
    let mut out = visible(parts.next().unwrap_or_default(), "\n");
    for part in parts {
        let end = part.iter().position(|&b| b == b'm').map_or(0, |at| at + 1);
        let (code, rest) = part.split_at(end);
        let color = [b"\x1b", code].concat();
        if std::str::from_utf8(&color).is_ok_and(is_sgr) {
            out.extend(color);
            out.extend(visible(rest, "\n"));
        } else {
            out.extend(visible(&[b"\x1b", part].concat(), "\n"));
        }
    }
    out.extend(RESET.bytes());
    out
}

/// `text` with the `%` escapes of zsh, last as in zsh, then through [`filter`]. A POSIX `PS1` or `PS2`
/// has no such escapes.
fn percent(sh: &Shell, text: Vec<u8>) -> Vec<u8> {
    let text = if sh.options.posix { text } else { promptfmt::expand(sh, &text) };
    filter(sh, text)
}

/// Starts `argv`, with its standard output on a pipe: the command of the async segment `segment`,
/// or of a call of `psh.async` at `place`, which ends the one that the place still runs. It has no
/// terminal: no input, and its messages would go into the line that the user types.
pub(crate) fn start(
    sh: &mut Shell,
    segment: Result<usize, &str>,
    argv: &[Vec<u8>],
) -> io::Result<()> {
    // High numbers: one of 0, 1 and 2 that is closed is not taken by these.
    let (read, write) = sys::pipe()?;
    let (read, write) = (high(read)?, high(write)?);
    let null = high(sys::open_file(b"/dev/null", Open::ReadWrite)?)?;
    let (name, then) = match segment {
        Ok(segment) => {
            let program = argv.first().map_or(b"".as_slice(), Vec::as_slice);
            (String::from_utf8_lossy(program).into_owned(), Then::Segment(segment))
        }
        Err(place) => {
            sh.prompt.stop(|command| !command.is_segment() && command.name == place);
            (place.to_owned(), Then::Call(high(sys::tmpfile()?.into())?.into()))
        }
    };
    let errors = match &then {
        Then::Call(file) => file.as_raw_fd(),
        Then::Segment(_) => null.as_raw_fd(),
    };
    let program = program(sh, argv);
    let read_raw = read.as_raw_fd();
    // A `SIGTERM` that comes at once waits until the child has its own action for it, not the one of
    // the shell.
    sys::block_signal(sys::SIGTERM);
    let child = sys::spawn(Some(Group { id: 0, tty: None }), || {
        // A script with no `#!` runs in this process, so these do not close at an exec.
        sys::close(read_raw);
        drop(std::mem::take(&mut sh.prompt));
        trap::set_interactive(sh, false);
        // The handler of a trap would take a `SIGTERM` that waits, and the exec would drop it.
        if sh.traps.get(&sys::SIGTERM).is_some_and(|action| !action.is_empty()) {
            sys::set_disposition(sys::SIGTERM, Disposition::Default);
        }
        sys::unblock_signals();
        let placed =
            sys::dup_to(null.as_raw_fd(), 0).and_then(|()| sys::dup_to(errors, 2)).and_then(|()| {
                drop(null);
                sys::move_fd(write, 1)
            });
        if placed.is_err() { 126 } else { exec_external("", 0, &program) }
    });
    sys::unblock_signals();
    let child = child?;
    let (pid, stage) = (child.id(), Stage::Reads(read.into()));
    let (status, out, started) = (None, Vec::new(), Instant::now());
    sh.prompt.list.push(Command { then, name, pid, status, out, stage, started });
    Ok(())
}
