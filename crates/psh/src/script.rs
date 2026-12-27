//! The run loop: reads and runs one complete command at a time (XCU 2.10).

use std::borrow::Cow;
use std::ffi::OsStr;
use std::fmt::Write as _;
use std::io::{self, Write};
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::atomic::Ordering;
use std::time::Instant;

use psh_editor::{Editor, Input, Keymap};
use psh_syntax::{ErrorKind, STACK_RAN_OUT, Span, TokenKind};

use crate::assist::Assist;
use crate::builtin::{fc, jobs, trap};
use crate::exec::{expand_var, run_list};
use crate::history::History;
use crate::lua;
use crate::policy;
use crate::prompt;
use crate::redir;
use crate::shell::{
    Exec, Flow, Shell, child_status, enough_stack, json_error, position, ran_out, report,
    report_line,
};
use crate::sys::{self, Disposition};
use crate::{bytes, hooks, ipc};

/// Runs the script `src`. Gives the exit status of the shell. A syntax error stops the script
/// with status 2 after the commands before it have run (XCU 2.8.1).
pub(crate) fn run(sh: &mut Shell, src: &str) -> u8 {
    let result =
        startup(sh).and_then(|_| run_loop(sh, &mut Cow::Borrowed(src), true, true, true, None));
    trap::exit(sh, result)
}

/// Runs the text of `-c`, like [`run`]. `set -v` does not show it: dash shows only text that it
/// reads from a file or from standard input.
pub(crate) fn run_command_string(sh: &mut Shell, src: &str) -> u8 {
    let result =
        startup(sh).and_then(|_| run_loop(sh, &mut Cow::Borrowed(src), true, false, false, None));
    trap::exit(sh, result)
}

/// Runs the text of `eval` in the shell `sh`. Gives the status of the last command, or 0
/// when there is none. A syntax error is an error of the built-in (XCU 2.8.1). No stack: runs nothing.
pub(crate) fn run_text(sh: &mut Shell, text: String) -> Exec {
    enough_stack().and_then(|()| run_loop(sh, &mut Cow::Owned(text), true, false, false, None))
}

/// Runs the text of the file `path` of `.`, like [`run_text`], but `set -v` shows it.
pub(crate) fn run_sourced(sh: &mut Shell, path: &Path, text: String) -> Exec {
    let outer = sh.file.replace(path.display().to_string());
    sh.calls.push((Rc::from(&b"source"[..]), Rc::from(path.as_os_str().as_bytes())));
    let result = run_file_text(sh, text);
    // As for a function: the EXIT trap sees the files that `exit` ends.
    if !matches!(result, Err(Flow::Exit(_))) {
        drop(sh.calls.pop());
    }
    sh.file = outer;
    // `return` ends the file, not the caller.
    match result {
        Err(Flow::Return(status)) => Ok(status),
        result => result,
    }
}

fn run_file_text(sh: &mut Shell, text: String) -> Exec {
    // A `## name: text` line documents `name` for `doc`.
    // Only a comment that starts its line counts, not text of a here-document or a string.
    for token in psh_syntax::parse(&text).tokens.iter().filter(|t| t.kind == TokenKind::Comment) {
        let before = text.get(..token.span.start).unwrap_or_default();
        let blank = before.rsplit('\n').next().is_some_and(|line| line.trim().is_empty());
        let comment = text.get(token.span.start..token.span.end).unwrap_or_default();
        if blank
            && let Some((name, doc)) =
                comment.strip_prefix("## ").and_then(|rest| rest.split_once(": "))
            && !name.is_empty()
            && !name.contains(char::is_whitespace)
        {
            drop(sh.docs.insert(name.into(), doc.trim_end().into()));
        }
    }
    run_loop(sh, &mut Cow::Owned(text), true, true, false, None)
}

/// Runs the script file `path` in the new shell `sh`. Gives 127 when the file is not found, 126 when it
/// can not be read.
pub(crate) fn run_file(sh: &mut Shell, path: &Path) -> u8 {
    let name = path.display();
    let bytes = match sys::read_file(path) {
        Ok(bytes) => bytes,
        Err(err) => {
            let status = if err.kind() == io::ErrorKind::NotFound { 127 } else { 126 };
            report_line(0, format_args!("{name}: {}", sys::error_text(&err)));
            return status;
        }
    };
    sh.calls.push((Rc::from(&b"main"[..]), Rc::from(path.as_os_str().as_bytes())));
    run(sh, &bytes::encode(&bytes))
}

/// Runs the script on standard input. Reads one line at a time and runs a command as soon as it is
/// complete, so that a command that reads standard input gets the rest of the script (XCU 3 `sh`,
/// INPUT FILES). An interactive shell first runs its startup files, reads with the editor
/// when standard input is a terminal, and goes on after an error (XCU 2.8.1). Gives the exit
/// status of the shell: at the end of input, the status of the last command.
pub(crate) fn run_stdin(sh: &mut Shell) -> u8 {
    if sh.options.repl
        && let Err(err) = hold_input()
    {
        report_line(0, format_args!("standard input: {}", sys::error_text(&err)));
        return 2;
    }
    let interactive = sh.options.interactive;
    let mut editor = (interactive && sys::is_tty(0)).then(Editor::default);
    let mut result = Ok(0);
    if interactive {
        trap::set_interactive(sh, true);
    }
    result = result.and_then(|_| startup(sh));
    if editor.is_some() {
        // After the startup files, so that they can set `HISTSIZE`.
        sh.history = History::open(sh);
    }
    if interactive && result.is_ok() {
        result = lua::fire(sh, "startup", ()).map(|_| 0);
    }
    // Only the editor has a wait that can answer.
    if editor.is_some() {
        ipc::open(sh);
    }
    loop {
        match result {
            Err(Flow::Error(_) | Flow::Fatal(_) | Flow::TooDeep) if interactive => {
                sh.status = child_status(result);
            }
            Ok(_) => {}
            flow => return leave(sh, flow),
        }
        result = run_loop(sh, &mut Cow::Owned(String::new()), false, true, false, editor.as_mut());
        if result.is_ok() && !jobs::warn_stopped(sh) {
            return leave(sh, Ok(sh.status));
        }
    }
}

/// The standard input of `--repl`, moved up: the shell reads its lines here, and its programs get
/// `/dev/null` on descriptor 0, so they do not take the next lines.
static REPL_INPUT: OnceLock<OwnedFd> = OnceLock::new();

fn hold_input() -> io::Result<()> {
    let input = redir::copy_above(0, &[])?;
    sys::move_fd(sys::open_file(b"/dev/null", sys::Open::Read)?, 0)?;
    drop(REPL_INPUT.set(input));
    Ok(())
}

/// The prompt of `--repl`, for a terminal only.
pub(crate) fn repl_prompt(more: bool) -> Vec<u8> {
    let tty = REPL_INPUT.get().is_some_and(|fd| sys::is_tty(fd.as_raw_fd()));
    match (tty, more) {
        (false, _) => Vec::new(),
        (true, false) => b"agent> ".to_vec(),
        (true, true) => b"...> ".to_vec(),
    }
}

/// Ends the interactive shell that owns the hooks: the `exit` hooks run, then the `EXIT` trap. A child
/// shell, such as a command substitution, ends through `trap::exit` alone.
fn leave(sh: &mut Shell, result: Exec) -> u8 {
    // An `os.exit` of a hook gives the status of the shell, before the trap runs.
    let result = lua::fire(sh, "exit", child_status(result)).map_or_else(Err, |_| result);
    trap::exit(sh, result)
}

/// Runs the startup files. A login shell runs `/etc/profile`, then `~/.profile`, as sh, dash and
/// bash do; an interactive shell runs `config.lua`, then the file that `ENV` names, after expansion
/// (XCU 2.5.3). Then every shell runs `~/.pshrc`, which a script stops at its guard. `--pure` (also
/// set by restricted mode and `--agent`) runs none of them.
fn startup(sh: &mut Shell) -> Exec {
    if sh.options.pure {
        return Ok(0);
    }
    if sh.options.login {
        source(sh, &system_profile())?;
        if let Some(profile) = home_file(sh, ".profile") {
            source(sh, &profile)?;
        }
    }
    if sh.options.interactive {
        let rc = home_file(sh, ".pshrc");
        if ![lua::config_path(sh), rc].iter().flatten().any(|file| file.exists()) {
            drop(writeln!(
                io::stderr(),
                "psh: no config yet; psh --init-config writes a commented starter"
            ));
        }
        // `config` has shown its error; the start goes on.
        let since = Instant::now();
        drop(lua::config(sh)?);
        sh.timings.borrow_mut().step("config.lua", since);
        let env = expand_var(sh, b"ENV");
        source(sh, Path::new(OsStr::from_bytes(&env)))?;
    }
    let since = sh.options.interactive.then(Instant::now);
    let rc = match home_file(sh, ".pshrc") {
        Some(rc) => source(sh, &rc),
        None => Ok(0),
    };
    if let Some(since) = since {
        sh.timings.borrow_mut().step(".pshrc", since);
    }
    if sh.options.interactive { rc.and_then(|_| lua::integrations(sh)) } else { rc }
}

/// The profile of the system for a login shell. On NixOS it sets the whole `PATH` and environment.
fn system_profile() -> PathBuf {
    // For tests only, so that they do not read the profile of the machine.
    #[cfg(feature = "test-hooks")]
    if let Some(path) = std::env::var_os("PSH_TEST_ETC_PROFILE") {
        return path.into();
    }
    "/etc/profile".into()
}

fn home_file(sh: &Shell, name: &str) -> Option<PathBuf> {
    sh.var(b"HOME").map(|home| Path::new(OsStr::from_bytes(home)).join(name))
}

/// Runs the file `path` as `.` does: a `return` ends it. A file that can not be read is passed
/// over, as in dash. An interactive shell goes on after an error in it.
fn source(sh: &mut Shell, path: &Path) -> Exec {
    match sourced(sh, path) {
        result @ Err(Flow::Error(_) | Flow::Fatal(_) | Flow::TooDeep) if sh.options.interactive => {
            Ok(child_status(result))
        }
        result => result,
    }
}

/// As [`source`], but an error that stops the file is the result.
fn sourced(sh: &mut Shell, path: &Path) -> Exec {
    let Ok(text) = sys::read_file(path) else {
        return Ok(0);
    };
    run_sourced(sh, path, bytes::encode(&text).into_owned())
}

/// Runs `config.lua` (`lua`) and `.pshrc` (`rc`) again, in the order of [`startup`], for the IPC
/// socket. Gives why a file failed.
pub(crate) fn reload(sh: &mut Shell, lua: bool, rc: bool) -> lua::Outcome<()> {
    let mut done = Ok(());
    if lua {
        lua::reset(sh);
        done = lua::config(sh)?;
    }
    if rc && let Some(path) = home_file(sh, ".pshrc") {
        match sourced(sh, &path) {
            Err(Flow::Error(_) | Flow::Fatal(_) | Flow::TooDeep) => {
                done = done.and(Err(format!("{}: failed", path.display())));
            }
            result => {
                result?;
            }
        }
    }
    if lua {
        lua::integrations(sh)?;
    }
    Ok(done)
}

/// The text of an alias value that replaced a word of the command that is read.
struct Substituted {
    name: String,
    start: usize,
    end: usize,

    /// True when the value ends with a blank, so that the next word is checked too.
    blank: bool,
}

/// True when `rest`, the text after a command name, has `|>` as its first operator.
#[cfg(feature = "data")]
fn starts_data(rest: &str) -> bool {
    // shortcut: an operator in a quoted word ends the look too early, which keeps the alias.
    rest.find([';', '&', '|', '\n', '(', ')', '<', '>'])
        .is_some_and(|at| rest.get(at..).is_some_and(|op| op.starts_with("|>")))
}

/// True when the lookup of `parse_next` takes the word `name` at `at` as an alias: it is an alias,
/// no substitution of the same name contains `at`, and the word is the command name, follows only
/// blanks after a substitution whose value ends with a blank, or starts a substituted value.
fn is_alias(
    sh: &Shell,
    src: &str,
    done: &[Substituted],
    name: &str,
    at: usize,
    command: bool,
) -> bool {
    // A row source before `|>` is the source, not the alias of its name.
    #[cfg(feature = "data")]
    if command
        && !sh.options.posix
        && crate::data::is_source(name.as_bytes())
        && src.get(at + name.len()..).is_some_and(starts_data)
    {
        return false;
    }
    sh.aliases.contains_key(name.as_bytes())
        && !done.iter().any(|d| d.name == name && (d.start..d.end).contains(&at))
        && (command
            || done.iter().any(|d| {
                // After a value that ends with a blank, or as the first word of a value that
                // replaced a word that was checked.
                let after = if d.blank { src.get(d.end..at) } else { None };
                let lead =
                    if (d.start..d.end).contains(&at) { src.get(d.start..at) } else { after };
                lead.is_some_and(|text| {
                    text.replace("\\\n", "").bytes().all(|b| b == b' ' || b == b'\t')
                })
            }))
}

/// Replaces the word at `span` with the value of its alias, and updates `done`.
fn substitute(sh: &Shell, src: &mut String, done: &mut Vec<Substituted>, span: Span) {
    let name = src.get(span.start..span.end).unwrap_or("").replace("\\\n", "");
    let value =
        bytes::encode(sh.aliases.get(name.as_bytes()).map_or(&[][..], Vec::as_slice)).into_owned();
    src.replace_range(span.start..span.end, &value);
    // Every earlier substitution is left of the span or holds it: the parser reads left to right.
    for d in done.iter_mut().filter(|d| d.end >= span.end) {
        d.end = d.end - (span.end - span.start) + value.len();
    }
    let end = span.start + value.len();
    let blank = value.ends_with([' ', '\t']);
    done.push(Substituted { name, start: span.start, end, blank });
}

/// Parses and runs the commands of `src` one at a time. `eof` is true when `src` is already the
/// whole script; otherwise an incomplete command makes the loop read one more line, from `editor`
/// or from standard input. With `show`, `set -v` writes the lines before the command that ends in
/// them runs.
#[expect(clippy::too_many_lines, reason = "one loop from an input to its status")]
fn run_loop(
    sh: &mut Shell,
    src: &mut Cow<'_, str>,
    mut eof: bool,
    show: bool,
    script: bool,
    mut editor: Option<&mut Editor>,
) -> Exec {
    // The loop of the prompt, not the one of a script, of `eval` or of a sourced file.
    let top = !eof && sh.options.interactive;
    // The loop that reads the inputs of `--repl`, not `eval`, a trap, a dot file or `-c`.
    let repl = sh.options.repl && !eof;
    let mut offset = 0;
    let mut shown = 0;
    let mut status = 0;
    let mut done = Vec::new();
    loop {
        // A prompt has no command that ends. Elsewhere the flag is of a command around this text.
        STACK_RAN_OUT.set(!top && STACK_RAN_OUT.get());
        let next = psh_syntax::parse_next(src, offset, sh.options.posix, &|name, at, command| {
            is_alias(sh, src, &done, name, at, command)
        });
        if let Some(span) = next.alias {
            substitute(sh, src.to_mut(), &mut done, span);
            continue;
        }
        // The parser ends a word at a final `\<newline>`, but the next line may continue it.
        let continued =
            next.tokens.last().is_some_and(|token| token.kind == TokenKind::LineContinuation);
        // The next line continues the command (`PS2`) or starts one (`PS1`).
        let more = match (next.errors.first(), next.command) {
            _ if continued && !eof => true,
            (Some(err), _) if err.kind == ErrorKind::Incomplete && !eof => true,
            (Some(err), _) if STACK_RAN_OUT.get() => return ran_out(sh, src, err.offset, None),
            (Some(err), _) => {
                let file = sh.file.as_ref().map_or_else(String::new, |file| format!("{file}: "));
                let message = format!("syntax error: {}", err.message);
                let named = format_args!("{file}{message}");
                if !json_error("parse", position(src, err.offset), "", 2, named) {
                    let text = format!("psh: {file}line {}: {message}\n", err.line);
                    drop(io::stderr().write_all(&bytes::lines_for(2, text.as_bytes())));
                }
                if repl {
                    // Only this input ends; the lines after it are new inputs.
                    show_status(true, 2);
                    src.to_mut().clear();
                    (offset, shown, status, sh.status) = (0, 0, 2, 2);
                    done.clear();
                    continue;
                }
                return Err(Flow::Fatal(2));
            }
            (None, Some(list)) => {
                if show {
                    show_lines(sh, src, &mut shown, next.end);
                }
                if !sh.options.noexec {
                    let marks = marks(editor.is_some());
                    mark(marks, "\x1b]133;C\x07");
                    // The hooks get the line as typed, not after the expansion of its aliases.
                    let typed = top.then(|| sh.history.pending.trim().to_owned());
                    let command = typed
                        .as_deref()
                        .unwrap_or_else(|| src.get(offset..next.end).unwrap_or_default().trim());
                    if top || repl {
                        sys::reset_limit();
                    }
                    if top {
                        prompt::wait(sh)?;
                        lua::fire(sh, "pre_exec", command)?;
                        hooks::run(sh, "preexec", &[bytes::decode(command).into_owned()])?;
                    }
                    let started = Instant::now();
                    // An error that a hook caught wrote no report.
                    sys::HINTED.store(false, Ordering::Relaxed);
                    let result = run_list(sh, src, &list);
                    let code = *result.as_ref().unwrap_or(&sh.status);
                    let took = started.elapsed();
                    if top {
                        sys::reset_limit();
                        lua::fire(sh, "post_exec", (command, code, took.as_secs_f64()))?;
                        let line = sh.history.pending.trim_end().to_owned();
                        if !line.is_empty() && !lua::fire(sh, "history_add", line)? {
                            sh.history.pending.clear();
                        }
                        sh.history.add(code, took);
                    }
                    mark(marks, &format!("\x1b]133;D;{code}\x07"));
                    let go_on = script && sh.options.interactive || repl;
                    status = match result {
                        Err(Flow::Discard) => {
                            sh.status = 1;
                            1
                        }
                        Err(Flow::Error(_) | Flow::Fatal(_) | Flow::TooDeep) if go_on => {
                            sh.status = child_status(result);
                            sh.status
                        }
                        // Errexit ends the input; the `exit` builtin ends the session.
                        Err(Flow::Exit(failed)) if repl && sh.errexited.replace(false) => {
                            sh.status = failed;
                            failed
                        }
                        result => result?,
                    };
                    show_status(repl, status);
                }
                offset = next.end;
                done.clear();
                continue;
            }
            (None, None) if eof => {
                if show {
                    show_lines(sh, src, &mut shown, src.len());
                }
                return Ok(status);
            }
            (None, None) => false,
        };
        if read_next(sh, editor.as_deref_mut(), src.to_mut(), more)? == 0 {
            eof = true;
        }
    }
}

/// Does the terminal get the semantic marks? Only the editor's prompts have them, and not on
/// a `dumb` terminal.
pub(crate) fn marks(editor: bool) -> bool {
    editor && std::env::var_os("TERM").is_some_and(|term| term != "dumb")
}

/// Writes a mark, which is an escape sequence that a terminal reads: no text of the shell.
fn mark(on: bool, text: &str) {
    if on {
        // A mark that can not be written has nowhere else to go.
        drop(io::stderr().write_all(text.as_bytes()));
    }
}

/// OSC 7: the host and the current folder as a `file` URL, percent-encoded. Empty when the folder
/// is not known.
fn folder_mark() -> String {
    let Some(cwd) = sys::cwd() else { return String::new() };
    let host = nix::unistd::gethostname().unwrap_or_default();
    let mut url = "\x1b]7;file://".to_owned();
    for byte in host.into_encoded_bytes().into_iter().chain(cwd) {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            url.push(char::from(byte));
        } else {
            // Writing to a `String` does not fail.
            let _ = write!(url, "%{byte:02X}");
        }
    }
    url.push('\x07');
    url
}

/// Appends the next line of input, with its newline, to `src`: from `editor`, or from standard
/// input after the prompt of an interactive shell. The prompt is `PS2` when `more`, else `PS1`
/// (XCU 2.5.3). Ctrl-C discards the command. Gives the number of bytes added, 0 at the end.
fn read_next(
    sh: &mut Shell,
    editor: Option<&mut Editor>,
    src: &mut String,
    more: bool,
) -> Result<usize, Flow> {
    if sh.options.interactive && !more {
        jobs::notify(sh);
        sh.exit_warning = sh.exit_warning.saturating_sub(1);
        sh.history.pending.clear();
        sh.history.sync();
        ipc::drain(sh);
        ipc::apply(sh)?;
        sh.prompt.number = sh.history.cmds.len() + 1;
        let status = sh.status;
        lua::fire(sh, "prompt", status)?;
        hooks::run(sh, "precmd", &[])?;
    }
    if !more && marks(editor.is_some()) {
        mark(true, &format!("{}\x1b]133;A\x07", folder_mark()));
    }
    let prompt = prompt::next(sh, more)?;
    let read = match editor {
        None => {
            let text = prompt.map_or_else(|text| text, |prompt| prompt.left.into_bytes());
            // A prompt that can not be written has nowhere else to go.
            drop(io::stderr().write_all(&text));
            sh.timings.borrow_mut().drawn();
            read_line(src)
        }
        Some(editor) => {
            // With `set -b` a job that ends is reported at once: SIGCHLD stops the wait for a key.
            let notify =
                sh.options.notify && sh.job_control && !sh.traps.contains_key(&sys::SIGCHLD);
            if notify {
                sys::set_disposition(sys::SIGCHLD, Disposition::Catch);
            }
            let keymap = if sh.options.vi { Keymap::Vi } else { Keymap::Emacs };
            let mut assist = Assist::new(sh, prompt::shown(prompt, more), more);
            let input = editor.read(keymap, &mut assist);
            // Also when the terminal is gone before the editor sees the signal.
            assist.sh.ipc.hang_up(&assist.sh.traps);
            let (flow, cmds, added) = (assist.flow, assist.cmds, assist.added);
            sh.history.cmds = cmds;
            sh.history.cmds.extend(added);
            if notify {
                sys::set_disposition(sys::SIGCHLD, Disposition::Default);
            }
            let line = match input {
                Ok(Input::Line(text)) => Ok(text + "\n"),
                Ok(Input::Edit(text)) => Ok(edit_line(sh, src, &text)? + "\n"),
                Ok(Input::Eof) => Ok(String::new()),
                Ok(Input::Interrupt) => return Err(flow.err().unwrap_or(Flow::Error(130))),
                Err(err) => Err(format!("terminal: {}", sys::error_text(&err))),
            };
            line.map(|line| {
                sh.history.pending.push_str(&line);
                src.push_str(&line);
                line.len()
            })
        }
    };
    read.map_err(|message| {
        report_line(src.matches('\n').count() + 1, message);
        Flow::Exit(2)
    })
}

/// `v` of vi mode: gives `old` after the editor changed it, and shows it as `fc` does. `$?` stays.
/// When the editor fails, the command that is read is discarded.
fn edit_line(sh: &mut Shell, src: &str, old: &str) -> Result<String, Flow> {
    // `VISUAL` and `EDITOR` run as commands of the shell.
    if policy::forbid(sh, src, src.len(), "an edit of the line") {
        return Err(Flow::Error(1));
    }
    let status = sh.status;
    let var = |name: &[u8]| sh.var(name).filter(|value| !value.is_empty());
    let editor = var(b"VISUAL").or_else(|| var(b"EDITOR")).unwrap_or(b"vi");
    let editor = String::from_utf8_lossy(editor).into_owned();
    let edited = fc::edit(sh, old, Some(editor));
    sh.status = status;
    let text = edited.map_err(|message| {
        report(src, src.len(), format_args!("v: {message}"));
        Flow::Error(1)
    })?;
    // A line that can not be written has nowhere else to go.
    drop(io::stderr().write_all(&bytes::lines_for(2, format!("{text}\n").as_bytes())));
    Ok(text)
}

/// With `set -v`, writes the text of `src` from `shown` to `end` to standard error. Moves `shown`
/// to `end` also when the option is off, so that `set -v` shows the lines after it.
fn show_lines(sh: &Shell, src: &str, shown: &mut usize, end: usize) {
    if sh.options.verbose
        && let Some(text) = src.get(*shown..end)
    {
        // A line that can not be written has nowhere else to go.
        drop(io::stderr().write_all(&bytes::decode(text)));
    }
    *shown = (*shown).max(end);
}

/// Appends the next line of standard input, with its newline, to `src`. The
/// bytes after the line belong to the commands that run next. Gives the number of bytes added.
fn read_line(src: &mut String) -> Result<usize, String> {
    let mut line = Vec::new();
    let mut buf = [0_u8; sys::LINE_BLOCK];
    let stdin = io::stdin();
    let input = REPL_INPUT.get().map_or_else(|| stdin.as_fd(), AsFd::as_fd);
    let buf = buf.get_mut(..sys::line_block(input)).unwrap_or_default();
    while !line.ends_with(b"\n") {
        match sys::read_until(input, buf, Some(b'\n')) {
            Ok(0) => break,
            Ok(read) => line.extend_from_slice(buf.get(..read).unwrap_or_default()),
            Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
            Err(err) => return Err(format!("standard input: {}", sys::error_text(&err))),
        }
    }
    let text = bytes::encode(&line);
    src.push_str(&text);
    Ok(text.len())
}

/// The line that `--repl` writes after each input.
fn show_status(repl: bool, status: u8) {
    // A line that can not be written has nowhere else to go.
    if repl {
        drop(writeln!(io::stderr(), "[status {status}]"));
    }
}
