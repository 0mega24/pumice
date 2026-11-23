//! The line editor of the interactive shell (0009). It reads keys from standard input, which must
//! be a terminal, and draws on standard error, where the prompt goes (XCU 2.5.3).

mod keymap;
mod screen;

use std::io;
use std::os::fd::AsFd;

use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use nix::sys::termios::{OutputFlags, SetArg, Termios, cfmakeraw, tcgetattr, tcsetattr};

use keymap::{Action, apply, lookup, vertical};
use screen::{Screen, watch_resize};

/// What the user gave at the prompt.
#[derive(Debug, PartialEq, Eq)]
pub enum Input {
    /// The line, without its newline.
    Line(String),

    /// Ctrl-C, or a signal that the shell catches: the line is discarded.
    Interrupt,

    /// Ctrl-D on an empty line, or the terminal is gone.
    Eof,
}

/// Reads one line at a time from the terminal.
#[derive(Debug, Default)]
pub struct Editor {
    /// The text that the last kill took out, which Ctrl-Y puts back.
    kill: String,
}

impl Editor {
    /// Writes `prompt` and reads one line. The terminal is in raw mode only while this waits for a
    /// key. A signal that the shell catches calls `on_signal` with the terminal in its old mode,
    /// after a newline; when it gives true, the prompt and the line come back, else the line is
    /// discarded. `history` is the older commands, oldest first, for Up, Down and Ctrl-R.
    ///
    /// # Errors
    ///
    /// The terminal can not be read, written or put in raw mode.
    pub fn read(
        &mut self,
        prompt: &str,
        history: &[String],
        on_signal: &mut dyn FnMut() -> bool,
    ) -> io::Result<Input> {
        watch_resize();
        let (mut line, mut cursor) = (String::new(), 0);
        loop {
            // The prompt goes out in raw mode: a key typed after it is never echoed or taken by
            // the old mode.
            let raw = Raw::enter()?;
            let mut screen = Screen::default();
            screen.draw(prompt, &line, cursor)?;
            match edit(&mut screen, prompt, history, (&mut line, &mut cursor), &mut self.kill) {
                Err(err) if err.kind() == io::ErrorKind::Interrupted => {
                    screen.finish(b"\n")?;
                    drop(raw);
                    if !on_signal() {
                        return Ok(Input::Interrupt);
                    }
                }
                Err(err) if err.kind() == io::ErrorKind::UnexpectedEof => return Ok(Input::Eof),
                result => return result,
            }
        }
    }
}

/// Edits `line` after `prompt` until Enter, Ctrl-C or Ctrl-D on an empty line.
fn edit(
    screen: &mut Screen,
    prompt: &str,
    history: &[String],
    (line, cursor): (&mut String, &mut usize),
    kill: &mut String,
) -> io::Result<Input> {
    // The place in `history` (its length: none) and the line being typed, which Down gives back.
    let (mut at, mut draft) = (history.len(), String::new());
    loop {
        match next_key(screen, prompt, line, *cursor)? {
            Key::Text(text) => {
                line.insert_str(*cursor, &text);
                *cursor += text.len();
            }
            Key::Seq(bytes) => match lookup(&bytes) {
                Some(Action::AcceptLine) => {
                    screen.finish(b"\n")?;
                    return Ok(Input::Line(std::mem::take(line)));
                }
                Some(Action::Interrupt) => {
                    screen.finish(b"^C\n")?;
                    return Ok(Input::Interrupt);
                }
                Some(Action::EndOfFile) if line.is_empty() => {
                    screen.finish(b"\n")?;
                    return Ok(Input::Eof);
                }
                Some(Action::ReverseSearch) => {
                    if let Some(text) = search(screen, history, line, cursor)? {
                        screen.finish(b"\n")?;
                        return Ok(Input::Line(text));
                    }
                }
                Some(Action::ClearScreen) => {
                    screen::write_err(b"\x1b[H\x1b[2J")?;
                    *screen = Screen::default();
                }
                Some(Action::UpLineOrHistory) => match vertical(line, *cursor, true) {
                    Some(to) => *cursor = to,
                    None if at > 0 => {
                        if at == history.len() {
                            draft.clone_from(line);
                        }
                        at -= 1;
                        recall(history.get(at), line, cursor);
                    }
                    None => {}
                },
                Some(Action::DownLineOrHistory) => match vertical(line, *cursor, false) {
                    Some(to) => *cursor = to,
                    None if at < history.len() => {
                        at += 1;
                        recall(history.get(at).or(Some(&draft)), line, cursor);
                    }
                    None => {}
                },
                Some(action) => apply(action, line, cursor, kill),
                None => {}
            },
        }
        screen.draw(prompt, line, *cursor)?;
    }
}

/// Puts `text` in the line, with the cursor at its end.
fn recall(text: Option<&String>, line: &mut String, cursor: &mut usize) {
    line.clone_from(text.unwrap_or(&String::new()));
    *cursor = line.len();
}

/// Ctrl-R: searches `history` back for the text typed. Enter gives the line to run; Ctrl-G and
/// Ctrl-C leave the search and keep `line`; another control key keeps the match in `line`.
fn search(
    screen: &mut Screen,
    history: &[String],
    line: &mut String,
    cursor: &mut usize,
) -> io::Result<Option<String>> {
    let (saved, mut query, mut found) = ((line.clone(), *cursor), String::new(), history.len());
    loop {
        let shown = history.get(found).map_or("", String::as_str);
        let prompt = format!("(reverse-i-search)`{query}': ");
        screen.draw(&prompt, shown, shown.len())?;
        // The search goes back from here: after the match for a typed key, before it for Ctrl-R.
        let mut from = history.len();
        match next_key(screen, &prompt, shown, shown.len())? {
            Key::Text(text) => {
                query.push_str(&text);
                from = if found < history.len() { found + 1 } else { from };
            }
            Key::Seq(key) => match key.as_slice() {
                [0x12] if found < history.len() => from = found,
                [0x07 | 0x03] => {
                    (*line, *cursor) = saved;
                    return Ok(None);
                }
                [0x08 | 0x7f] => drop(query.pop()),
                [0x12] => {}
                other => {
                    if found < history.len() {
                        recall(history.get(found), line, cursor);
                    }
                    // Enter runs the match, as in bash.
                    return Ok((other == b"\r" || other == b"\n").then(|| line.clone()));
                }
            },
        }
        let hit = history.get(..from).and_then(|old| old.iter().rposition(|c| c.contains(&query)));
        found = if query.is_empty() { history.len() } else { hit.unwrap_or(history.len()) };
    }
}

/// The terminal in raw mode; the old mode comes back on drop, also when a panic unwinds.
struct Raw(Termios);

impl Raw {
    fn enter() -> io::Result<Self> {
        let old = tcgetattr(io::stdin())?;
        let mut raw = old.clone();
        cfmakeraw(&mut raw);
        // Output keeps its processing, so that a newline of the prompt starts a line.
        raw.output_flags.insert(OutputFlags::OPOST);
        // TCSADRAIN, not TCSAFLUSH: keys typed ahead stay for the next read.
        tcsetattr(io::stdin(), SetArg::TCSADRAIN, &raw)?;
        Ok(Self(old))
    }
}

impl Drop for Raw {
    fn drop(&mut self) {
        // A terminal that can not be set back has nothing else to try.
        let _ = tcsetattr(io::stdin(), SetArg::TCSADRAIN, &self.0);
    }
}

/// A key as the terminal sends it.
enum Key {
    /// Characters to insert.
    Text(String),

    /// The bytes of a control key, an Alt key or a sequence of keys such as an arrow.
    Seq(Vec<u8>),
}

/// How long a lone ESC waits for the rest of a sequence, in milliseconds.
const ESC_WAIT: u8 = 50;

/// How long the wait for a key lasts before it looks for a resize again, in milliseconds. A
/// `SIGWINCH` that comes between the check and the wait gives no interruption; this bounds the delay.
const RESIZE_POLL: u8 = 250;

/// Reads a key. A resize of the terminal draws `prompt`, `line` and `cursor` again and waits for
/// the key.
fn next_key(screen: &mut Screen, prompt: &str, line: &str, cursor: usize) -> io::Result<Key> {
    loop {
        if screen::take_resize() {
            screen.resize(prompt, line, cursor)?;
        }
        match poll_stdin(RESIZE_POLL) {
            Ok(true) => return read_key(),
            Ok(false) => {}
            Err(err) if err.kind() == io::ErrorKind::Interrupted && screen::resize_pending() => {}
            Err(err) => return Err(err),
        }
    }
}

/// Reads the bytes of one key.
fn read_key() -> io::Result<Key> {
    let lead = read_byte()?;
    if lead != 0x1b {
        return Ok(match lead {
            0x20..=0x7e | 0x80.. => Key::Text(utf8(lead)?.unwrap_or_default()),
            control => Key::Seq(vec![control]),
        });
    }
    let mut key = vec![lead];
    // ESC alone is the key; Alt and the sequences of arrows send the next byte at once.
    if !poll_stdin(ESC_WAIT)? {
        return Ok(Key::Seq(key));
    }
    key.push(read_byte()?);
    if matches!(key.last(), Some(b'[' | b'O')) {
        // The parameters, then the final byte.
        loop {
            let byte = read_byte()?;
            key.push(byte);
            if (0x40..=0x7e).contains(&byte) {
                break;
            }
        }
    }
    Ok(Key::Seq(key))
}

/// Waits up to `ms` milliseconds for a byte on the terminal. Gives true when one can be read.
fn poll_stdin(ms: u8) -> io::Result<bool> {
    let stdin = io::stdin();
    let mut fds = [PollFd::new(stdin.as_fd(), PollFlags::POLLIN)];
    Ok(poll(&mut fds, PollTimeout::from(ms))? > 0)
}

/// Reads one byte with no buffer, so that a command that runs next gets the keys after its line.
/// A caught signal gives `Interrupted`, the end of input `UnexpectedEof`.
fn read_byte() -> io::Result<u8> {
    let mut byte = [0_u8; 1];
    match nix::unistd::read(io::stdin(), &mut byte) {
        Ok(0) => Err(io::ErrorKind::UnexpectedEof.into()),
        Ok(_) => Ok(byte[0]),
        Err(err) => Err(err.into()),
    }
}

/// Reads the rest of the UTF-8 character that starts with `lead`. `None` when it is not valid.
fn utf8(lead: u8) -> io::Result<Option<String>> {
    let width = match lead {
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf7 => 4,
        _ => 1,
    };
    let mut bytes = vec![lead];
    while bytes.len() < width {
        bytes.push(read_byte()?);
    }
    Ok(String::from_utf8(bytes).ok())
}
