//! What the editor draws: the prompt and the buffer as rows of the terminal, the cursor by display
//! columns, and a redraw that writes only the rows from the first one that changed.

use std::fmt::Write as _;
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};

use nix::sys::signal::{SaFlags, SigAction, SigHandler, SigSet, Signal, sigaction};
use unicode_width::UnicodeWidthChar;

/// Set by the `SIGWINCH` handler; `take_resize` reads and clears it.
static RESIZED: AtomicBool = AtomicBool::new(false);

extern "C" fn on_resize(_: i32) {
    RESIZED.store(true, Ordering::Relaxed);
}

/// Makes `SIGWINCH` interrupt a read of the terminal, so that the editor draws again.
pub(crate) fn watch_resize() {
    // No SA_RESTART: the blocked read must return.
    let action = SigAction::new(SigHandler::Handler(on_resize), SaFlags::empty(), SigSet::empty());
    #[expect(unsafe_code, reason = "sigaction() is unsafe because a handler can be any function")]
    // SAFETY: the handler only stores in an atomic, which is async-signal-safe.
    let _ = unsafe { sigaction(Signal::SIGWINCH, &action) };
    RESIZED.store(false, Ordering::Relaxed);
}

/// Has the terminal changed its size since `take_resize`?
pub(crate) fn resize_pending() -> bool {
    RESIZED.load(Ordering::Relaxed)
}

/// Did the terminal change its size since the last call?
pub(crate) fn take_resize() -> bool {
    RESIZED.swap(false, Ordering::Relaxed)
}

/// The width of the terminal in columns; 80 when it is not known.
fn columns() -> usize {
    use std::os::fd::AsRawFd;

    let mut size = nix::libc::winsize { ws_row: 0, ws_col: 0, ws_xpixel: 0, ws_ypixel: 0 };
    #[expect(unsafe_code, reason = "ioctl has no safe wrapper")]
    // SAFETY: TIOCGWINSZ writes one `winsize` through a valid pointer.
    let status =
        unsafe { nix::libc::ioctl(io::stdin().as_raw_fd(), nix::libc::TIOCGWINSZ, &mut size) };
    match usize::from(size.ws_col) {
        0 => 80,
        _ if status == -1 => 80,
        cols => cols,
    }
}

/// The columns of a character; a control character has none.
pub(crate) fn char_width(c: char) -> usize {
    c.width().unwrap_or(0)
}

/// The text of each row of the terminal, and the row and column of the cursor.
struct Frame {
    rows: Vec<String>,
    cursor: (usize, usize),
}

/// Each character of `prompt` and whether it belongs to an escape sequence (color, title), which
/// takes no column.
fn escapes(prompt: &str) -> impl Iterator<Item = (char, bool)> + '_ {
    // 0: text, 1: after ESC, 2: in a CSI sequence, 3: in an OSC sequence.
    let mut state = 0_u8;
    prompt.chars().map(move |c| {
        let hidden = state != 0 || c == '\x1b';
        state = match (state, c) {
            (0 | 3, '\x1b') => 1,
            (1, '[') => 2,
            (1, ']') => 3,
            (2, '@'..='~') | (3, '\x07') | (1, _) => 0,
            (other, _) => other,
        };
        (c, hidden)
    })
}

/// Puts the prompt and the line in rows of `width` columns. A newline starts a row, a character
/// that does not fit goes to the next row, and a row that is full is followed by a row, which holds
/// the cursor when it is at the end of the full row.
fn layout(prompt: &str, line: &str, cursor: usize, width: usize) -> Frame {
    let mut rows = vec![String::new()];
    let (mut col, mut at) = (0, (0, 0));
    let chars = escapes(prompt)
        .map(|(c, hidden)| (None, c, hidden))
        .chain(line.char_indices().map(|(i, c)| (Some(i), c, false)));
    for (i, c, hidden) in chars {
        let cols = match c {
            _ if hidden => 0,
            '\t' => 8 - col % 8,
            _ => char_width(c),
        };
        if cols > 0 && col > 0 && col + cols > width {
            rows.push(String::new());
            col = 0;
        }
        if i == Some(cursor) {
            at = (rows.len() - 1, col);
        }
        let Some(row) = rows.last_mut() else { break };
        match c {
            '\n' => {
                rows.push(String::new());
                col = 0;
            }
            '\t' => {
                row.extend(std::iter::repeat_n(' ', cols));
                col += cols;
            }
            // A control character that is not in an escape sequence has no shape.
            _ if !hidden && c.width().is_none() => {}
            _ => {
                row.push(c);
                col += cols;
            }
        }
        if col >= width {
            rows.push(String::new());
            col = 0;
        }
    }
    if cursor == line.len() {
        at = (rows.len() - 1, col);
    }
    Frame { rows, cursor: at }
}

/// Appends the control sequence that moves the cursor `n` places: `A` up, `B` down, `C` right.
fn csi(out: &mut String, n: usize, direction: char) {
    // Writing to a `String` does not fail.
    let _ = write!(out, "\x1b[{n}{direction}");
}

/// Moves the cursor from the row `from` to the row `to`.
fn move_rows(out: &mut String, from: usize, to: usize) {
    match to.cmp(&from) {
        std::cmp::Ordering::Less => csi(out, from - to, 'A'),
        std::cmp::Ordering::Greater => csi(out, to - from, 'B'),
        std::cmp::Ordering::Equal => {}
    }
}

/// The rows on the terminal now, and the row that holds the cursor.
#[derive(Debug, Default)]
pub(crate) struct Screen {
    rows: Vec<String>,
    row: usize,
}

impl Screen {
    /// Draws the prompt and the line again, and puts the terminal cursor at the byte `cursor`.
    pub(crate) fn draw(&mut self, prompt: &str, line: &str, cursor: usize) -> io::Result<()> {
        write_err(self.render(prompt, line, cursor, columns()).as_bytes())
    }

    /// The terminal has another width and wraps the old text again: goes to the top of it, where
    /// the new width puts it, clears down, and draws.
    pub(crate) fn resize(&mut self, prompt: &str, line: &str, cursor: usize) -> io::Result<()> {
        let mut out = String::new();
        move_rows(&mut out, layout(prompt, line, cursor, columns()).cursor.0, 0);
        out.push_str("\r\x1b[J");
        write_err(out.as_bytes())?;
        *self = Self::default();
        self.draw(prompt, line, cursor)
    }

    /// Moves below the last row and writes `text`, which ends the line.
    pub(crate) fn finish(&mut self, text: &[u8]) -> io::Result<()> {
        let mut out = String::new();
        move_rows(&mut out, self.row, self.rows.len().saturating_sub(1));
        out.push_str(&String::from_utf8_lossy(text));
        write_err(out.as_bytes())?;
        *self = Self::default();
        Ok(())
    }

    /// The bytes that change the terminal from `self.rows` to the new rows: they start at the first
    /// row that differs and end with the cursor in place. The work is the size of the buffer for the
    /// layout and the size of the changed rows for the output.
    fn render(&mut self, prompt: &str, line: &str, cursor: usize, width: usize) -> String {
        let new = layout(prompt, line, cursor, width);
        let old = &self.rows;
        let first = old.iter().zip(&new.rows).take_while(|(a, b)| a == b).count();
        let start = first.min(old.len().saturating_sub(1));
        let mut out = String::new();
        move_rows(&mut out, self.row, start);
        for (r, text) in new.rows.iter().enumerate().skip(first) {
            if r > start {
                // The terminal is in raw mode with output processing, so a newline also returns.
                out.push('\n');
            } else if !old.is_empty() {
                out.push('\r');
            }
            // The row of the old frame can hold more text than the new one.
            if r < old.len() {
                out.push_str("\x1b[K");
            }
            out.push_str(text);
        }
        let wrote = first < new.rows.len();
        if new.rows.len() < old.len() {
            out.push_str(if wrote { "\x1b[J" } else { "\r\x1b[J" });
        }
        let (row, col) = new.cursor;
        move_rows(&mut out, if wrote { new.rows.len() - 1 } else { start }, row);
        out.push('\r');
        if col > 0 {
            csi(&mut out, col, 'C');
        }
        self.rows = new.rows;
        self.row = row;
        out
    }
}

pub(crate) fn write_err(bytes: &[u8]) -> io::Result<()> {
    let mut err = io::stderr().lock();
    err.write_all(bytes)?;
    err.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0017: a key press on a buffer of 1,000 characters redraws in less than 16 ms.
    #[test]
    fn a_key_press_on_a_long_buffer_redraws_within_the_budget() {
        let mut line = "x\u{65e5}".repeat(500);
        let mut screen = Screen::default();
        drop(screen.render("$ ", &line, 500, 80));
        let start = std::time::Instant::now();
        for _ in 0..100 {
            line.insert(500, 'k');
            drop(screen.render("$ ", &line, 501, 80));
        }
        let each = start.elapsed() / 100;
        eprintln!("redraw of a key press, 1,100 characters: {each:?}");
        assert!(each < std::time::Duration::from_millis(16), "{each:?}");
    }
}
