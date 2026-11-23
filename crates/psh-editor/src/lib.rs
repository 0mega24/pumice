//! The line editor of the interactive shell (0009). It reads keys from standard input, which must
//! be a terminal, and draws on standard error, where the prompt goes (XCU 2.5.3).

mod keymap;
mod screen;
mod vi;

use std::io;
use std::os::fd::AsFd;

use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use nix::sys::termios::{OutputFlags, SetArg, Termios, cfmakeraw, tcgetattr, tcsetattr};

use keymap::{Action, apply, lookup, vertical};
use screen::{Screen, watch_resize};
use vi::Vi;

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

/// The keys that edit the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keymap {
    Emacs,
    Vi,
}

/// Reads one line at a time from the terminal.
#[derive(Debug, Default)]
pub struct Editor {
    /// The text that the last kill took out, which Ctrl-Y puts back.
    kill: String,

    /// Whether the terminal has the kitty keyboard protocol; `None` until the first prompt asks.
    kitty: Option<bool>,
}

impl Editor {
    /// Writes `prompt` and reads one line. The terminal is in raw mode only while this waits for a
    /// key. A signal that the shell catches calls `on_signal` with the terminal in its old mode,
    /// after a newline; when it gives true, the prompt and the line come back, else the line is
    /// discarded. `history` is the older commands, oldest first, for Up, Down and Ctrl-R. `keymap`
    /// gives the keys for this line.
    ///
    /// # Errors
    ///
    /// The terminal can not be read, written or put in raw mode.
    pub fn read(
        &mut self,
        prompt: &str,
        history: &[String],
        keymap: Keymap,
        on_signal: &mut dyn FnMut() -> bool,
    ) -> io::Result<Input> {
        watch_resize();
        let kitty = if let Some(kitty) = self.kitty {
            kitty
        } else {
            // `dumb` is a terminal that has no escape sequences.
            let smart = std::env::var_os("TERM").is_some_and(|term| term != "dumb");
            let _raw = Raw::enter(false)?;
            *self.kitty.insert(smart && query_kitty()?)
        };
        let (mut line, mut cursor) = (String::new(), 0);
        loop {
            // The prompt goes out in raw mode: a key typed after it is never echoed or taken by
            // the old mode.
            let raw = Raw::enter(kitty)?;
            let mut screen = Screen::default();
            screen.draw(prompt, &line, cursor)?;
            match edit(
                &mut screen,
                prompt,
                history,
                keymap,
                (&mut line, &mut cursor),
                &mut self.kill,
            ) {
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
    keymap: Keymap,
    (line, cursor): (&mut String, &mut usize),
    kill: &mut String,
) -> io::Result<Input> {
    let mut vi = (keymap == Keymap::Vi).then(Vi::default);
    // The key after an ESC that vi mode took apart.
    let mut pending = None;
    // The place in `history` (its length: none) and the line being typed, which Down gives back.
    let (mut at, mut draft) = (history.len(), String::new());
    loop {
        let key = match pending.take() {
            Some(key) => key,
            None => next_key(screen, prompt, line, *cursor)?,
        };
        let action = match (key, vi.as_mut()) {
            (Key::Text(text), Some(vi)) if vi.in_command_mode() => {
                text.chars().next().and_then(|c| vi.command(c, line, cursor, kill))
            }
            (Key::Text(text), _) => {
                line.insert_str(*cursor, &text);
                *cursor += text.len();
                None
            }
            // In vi mode, ESC and the key typed at once are two keys; an arrow key is not.
            (Key::Seq(bytes), Some(vi))
                if let [0x1b, byte] = *bytes.as_slice()
                    && !b"[O".contains(&byte) =>
            {
                vi.escape(line, cursor);
                pending = Some(match byte {
                    byte @ 0x20..=0x7e => Key::Text(char::from(byte).to_string()),
                    byte => Key::Seq(vec![byte]),
                });
                None
            }
            (Key::Seq(bytes), Some(vi)) if bytes == [0x1b] => {
                vi.escape(line, cursor);
                None
            }
            (Key::Seq(bytes), _) => lookup(&bytes),
        };
        match action {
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
            Some(Action::ViSearch) => {
                if let Some(found) = vi_search(screen, history.get(..at).unwrap_or_default())? {
                    if at == history.len() {
                        draft.clone_from(line);
                    }
                    at = found;
                    recall(history.get(at), line, cursor);
                }
            }
            Some(action) => apply(action, line, cursor, kill),
            None => {}
        }
        if vi.as_ref().is_some_and(Vi::in_command_mode) {
            vi::clamp(line, cursor);
        }
        screen.draw(prompt, line, *cursor)?;
    }
}

/// `/` of vi mode: reads a text and gives the index of the newest of `old` that holds it. Enter
/// ends the text; any other control key gives `None`.
fn vi_search(screen: &mut Screen, old: &[String]) -> io::Result<Option<usize>> {
    let mut query = String::new();
    loop {
        screen.draw("/", &query, query.len())?;
        match next_key(screen, "/", &query, query.len())? {
            Key::Text(text) => query.push_str(&text),
            Key::Seq(key) => match key.as_slice() {
                [0x08 | 0x7f] => drop(query.pop()),
                [b'\r' | b'\n'] => break,
                _ => return Ok(None),
            },
        }
    }
    Ok(old.iter().rposition(|command| !query.is_empty() && command.contains(&query)))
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

/// The terminal in raw mode; the old mode comes back on drop, also when a panic unwinds. With
/// `kitty`, the keyboard flags are pushed on entry and popped on drop.
struct Raw(Termios, bool);

impl Raw {
    fn enter(kitty: bool) -> io::Result<Self> {
        let old = tcgetattr(io::stdin())?;
        let mut raw = old.clone();
        cfmakeraw(&mut raw);
        // Output keeps its processing, so that a newline of the prompt starts a line.
        raw.output_flags.insert(OutputFlags::OPOST);
        // TCSADRAIN, not TCSAFLUSH: keys typed ahead stay for the next read.
        tcsetattr(io::stdin(), SetArg::TCSADRAIN, &raw)?;
        if kitty {
            // Flag 1: keys that are ambiguous in the legacy encoding come as `CSI code ; mods u`.
            screen::write_err(b"\x1b[>1u")?;
        }
        Ok(Self(old, kitty))
    }
}

impl Drop for Raw {
    fn drop(&mut self) {
        // A terminal that can not be set back has nothing else to try.
        if self.1 {
            drop(screen::write_err(b"\x1b[<u"));
        }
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

/// Asks the terminal for the kitty keyboard flags (`CSI ? u`). Only a terminal that has the
/// protocol answers. A key typed in the wait is taken for the answer: shortcut, it is lost, and
/// only at the first prompt.
fn query_kitty() -> io::Result<bool> {
    screen::write_err(b"\x1b[?u")?;
    Ok(poll_stdin(ESC_WAIT)?
        && matches!(read_key()?, Key::Seq(key) if key.starts_with(b"\x1b[?") && key.ends_with(b"u")))
}

/// Turns the kitty key `CSI code ; mods u` into the key that the legacy encoding gives, so that
/// the keymaps have one table. Ctrl with Tab, Enter, Backspace or Esc as a letter has no legacy
/// key: it stays as it came and no keymap binds it.
fn kitty_key(seq: &[u8]) -> Option<Key> {
    let params = std::str::from_utf8(seq.strip_prefix(b"\x1b[")?.strip_suffix(b"u")?).ok()?;
    let (code, mods) = params.split_once(';').unwrap_or((params, "1"));
    let c = char::from_u32(code.split(':').next()?.parse().ok()?)?;
    let mods = mods.split(':').next()?.parse::<u32>().ok()?.saturating_sub(1);
    let mut bytes = Vec::new();
    if mods & 2 != 0 {
        bytes.push(0x1b);
    }
    if mods & 4 != 0 {
        if !(c.is_ascii_alphabetic() || "@[\\]^_".contains(c)) || "himHIM[".contains(c) {
            return Some(Key::Seq(seq.to_vec()));
        }
        bytes.extend(u8::try_from(c.to_ascii_uppercase()).map(|b| b & 0x1f));
    } else if bytes.is_empty() && !c.is_ascii_control() {
        return Some(Key::Text(c.to_string()));
    } else {
        bytes.extend(c.to_string().bytes());
    }
    Some(Key::Seq(bytes))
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
    Ok(kitty_key(&key).unwrap_or(Key::Seq(key)))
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
