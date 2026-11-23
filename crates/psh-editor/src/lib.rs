//! The line editor of the interactive shell (0009). It reads keys from standard input, which must
//! be a terminal, and draws on standard error, where the prompt goes (XCU 2.5.3).

use std::io::{self, Write};

use nix::sys::termios::{OutputFlags, SetArg, Termios, cfmakeraw, tcgetattr, tcsetattr};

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
pub struct Editor;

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
        let (mut line, mut cursor) = (String::new(), 0);
        loop {
            // The prompt goes out in raw mode: a key typed after it is never echoed or taken by
            // the old mode.
            let raw = Raw::enter()?;
            write_err(prompt.as_bytes())?;
            // shortcut: a redraw goes back to the start of the line only, so a prompt with a
            // newline shows its last line again; the multi-line buffer of I4 redraws all of it.
            let last = prompt.rsplit('\n').next().unwrap_or_default();
            if !line.is_empty() {
                draw(last, &line, cursor)?;
            }
            match edit(last, history, &mut line, &mut cursor) {
                Err(err) if err.kind() == io::ErrorKind::Interrupted => {
                    write_err(b"\n")?;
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
    prompt: &str,
    history: &[String],
    line: &mut String,
    cursor: &mut usize,
) -> io::Result<Input> {
    // The place in `history` (its length: none) and the line being typed, which Down gives back.
    let (mut at, mut draft) = (history.len(), String::new());
    loop {
        match read_byte()? {
            b'\r' | b'\n' => {
                write_err(b"\n")?;
                return Ok(Input::Line(std::mem::take(line)));
            }
            0x03 => {
                write_err(b"^C\n")?;
                return Ok(Input::Interrupt);
            }
            0x04 if line.is_empty() => {
                write_err(b"\n")?;
                return Ok(Input::Eof);
            }
            0x04 => delete(line, *cursor),
            0x12 => {
                if let Some(text) = search(history, line, cursor)? {
                    write_err(b"\n")?;
                    return Ok(Input::Line(text));
                }
            }
            0x01 => *cursor = 0,
            0x05 => *cursor = line.len(),
            0x08 | 0x7f => {
                if *cursor > 0 {
                    *cursor = before(line, *cursor);
                    delete(line, *cursor);
                }
            }
            0x1b => match escape()?.as_slice() {
                b"[C" | b"OC" => *cursor = after(line, *cursor),
                b"[D" | b"OD" => *cursor = before(line, *cursor),
                b"[H" | b"OH" | b"[1~" | b"[7~" => *cursor = 0,
                b"[F" | b"OF" | b"[4~" | b"[8~" => *cursor = line.len(),
                b"[3~" => delete(line, *cursor),
                b"[A" | b"OA" if at > 0 => {
                    if at == history.len() {
                        draft.clone_from(line);
                    }
                    at -= 1;
                    recall(history.get(at), line, cursor);
                }
                b"[B" | b"OB" if at < history.len() => {
                    at += 1;
                    recall(history.get(at).or(Some(&draft)), line, cursor);
                }
                _ => {}
            },
            lead @ 0x20.. => {
                if let Some(text) = utf8(lead)? {
                    line.insert_str(*cursor, &text);
                    *cursor += text.len();
                }
            }
            _ => {}
        }
        draw(prompt, line, *cursor)?;
    }
}

/// Puts `text` in the line, with the cursor at its end.
fn recall(text: Option<&String>, line: &mut String, cursor: &mut usize) {
    // shortcut: a command of many lines draws as one line; the multi-line buffer of I4 shows it.
    line.clone_from(text.unwrap_or(&String::new()));
    *cursor = line.len();
}

/// Ctrl-R: searches `history` back for the text typed. Enter gives the line to run; Ctrl-G and
/// Ctrl-C leave the search and keep `line`; another control key keeps the match in `line`.
fn search(history: &[String], line: &mut String, cursor: &mut usize) -> io::Result<Option<String>> {
    let (saved, mut query, mut found) = ((line.clone(), *cursor), String::new(), history.len());
    loop {
        let shown = history.get(found).map_or("", String::as_str);
        draw(&format!("(reverse-i-search)`{query}': "), shown, shown.len())?;
        // The search goes back from here: after the match for a typed key, before it for Ctrl-R.
        let mut from = history.len();
        match read_byte()? {
            0x12 if found < history.len() => from = found,
            0x07 | 0x03 => {
                (*line, *cursor) = saved;
                return Ok(None);
            }
            0x08 | 0x7f => drop(query.pop()),
            lead @ 0x20.. => {
                if let Some(text) = utf8(lead)? {
                    query.push_str(&text);
                    from = if found < history.len() { found + 1 } else { from };
                }
            }
            0x12 => {}
            key => {
                if key == 0x1b {
                    drop(escape()?);
                }
                if found < history.len() {
                    recall(history.get(found), line, cursor);
                }
                // Enter runs the match, as in bash.
                return Ok((key == b'\r' || key == b'\n').then(|| line.clone()));
            }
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

/// Reads the rest of an escape sequence after ESC: `[` or `O`, the parameters and the final byte.
fn escape() -> io::Result<Vec<u8>> {
    // shortcut: ESC alone takes the next key as part of a sequence; the keymaps of I4 add a time
    // limit.
    let mut sequence = Vec::new();
    loop {
        let byte = read_byte()?;
        sequence.push(byte);
        let introducer = sequence.len() == 1 && matches!(byte, b'[' | b'O');
        if !introducer && (0x40..=0x7e).contains(&byte) {
            break;
        }
    }
    Ok(sequence)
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

/// The byte index of the character before `cursor`.
fn before(line: &str, cursor: usize) -> usize {
    line.get(..cursor).and_then(|head| head.char_indices().next_back()).map_or(0, |(at, _)| at)
}

/// The byte index after the character at `cursor`.
fn after(line: &str, cursor: usize) -> usize {
    cursor + line.get(cursor..).and_then(|tail| tail.chars().next()).map_or(0, char::len_utf8)
}

/// Deletes the character at `cursor`.
fn delete(line: &mut String, cursor: usize) {
    line.replace_range(cursor..after(line, cursor), "");
}

/// Draws the prompt and the line again, and puts the terminal cursor at `cursor`.
fn draw(prompt: &str, line: &str, cursor: usize) -> io::Result<()> {
    // shortcut: one column for each character; I4 adds wide characters.
    let back = line.get(cursor..).map_or(0, |tail| tail.chars().count());
    let mut out = Vec::with_capacity(prompt.len() + line.len() + 16);
    write!(out, "\r{prompt}{line}\x1b[K")?;
    if back > 0 {
        write!(out, "\x1b[{back}D")?;
    }
    write_err(&out)
}

fn write_err(bytes: &[u8]) -> io::Result<()> {
    let mut err = io::stderr().lock();
    err.write_all(bytes)?;
    err.flush()
}
