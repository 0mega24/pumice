//! What the editor draws: the prompt and the buffer as rows of the terminal, the cursor by display
//! columns, and a redraw that writes only the rows from the first one that changed.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{self, Write};
use std::ops::Range;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd, RawFd};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use nix::fcntl::OFlag;
use nix::sys::signal::{SaFlags, SigAction, SigHandler, SigSet, Signal, sigaction};
use unicode_width::UnicodeWidthChar;

use crate::Host;
use crate::menu::Menu;

/// The look of a part of what the shell shows: one for each kind of token of the line, one for the
/// suggestion, two for the menu and seven for the table of data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Style {
    Command,
    Unknown,
    Keyword,
    String,
    Variable,
    Operator,
    Comment,
    Error,
    Suggestion,
    Description,
    Chosen,
    TableBorder,
    TableIndex,
    TableHeader,
    TableNumber,
    TableString,
    TableBool,
    TableNested,
    TableMatch,
}

/// The SGR sequences that take the place of the default ones.
pub type Theme = BTreeMap<Style, String>;

/// Each style with its name in a theme and its default SGR sequence.
const STYLES: [(Style, &str, &str); 19] = [
    (Style::Command, "command", "\x1b[32m"),
    (Style::Unknown, "unknown", "\x1b[31m"),
    (Style::Keyword, "keyword", "\x1b[34m"),
    (Style::String, "string", "\x1b[33m"),
    (Style::Variable, "variable", "\x1b[36m"),
    (Style::Operator, "operator", "\x1b[35m"),
    (Style::Comment, "comment", "\x1b[90m"),
    (Style::Error, "error", "\x1b[31;4m"),
    (Style::Suggestion, "suggestion", "\x1b[2m"),
    (Style::Description, "description", "\x1b[33m"),
    (Style::Chosen, "chosen", "\x1b[7m"),
    (Style::TableBorder, "table_border", "\x1b[2m"),
    (Style::TableIndex, "table_index", "\x1b[2m"),
    (Style::TableHeader, "table_header", "\x1b[1;35m"),
    (Style::TableNumber, "table_number", "\x1b[36m"),
    (Style::TableString, "table_string", ""),
    (Style::TableBool, "table_bool", "\x1b[36m"),
    (Style::TableNested, "table_nested", "\x1b[2m"),
    (Style::TableMatch, "table_match", "\x1b[1;31m"),
];

impl Style {
    /// The style called `name` in a theme.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        STYLES.iter().find(|style| style.1 == name).map(|style| style.0)
    }

    /// The SGR sequence of the style in `theme`.
    #[must_use]
    pub fn sgr(self, theme: &Theme) -> &str {
        let default = || STYLES.iter().find(|style| style.0 == self).map_or("", |style| style.2);
        theme.get(&self).map_or_else(default, String::as_str)
    }
}

/// Is `text` only SGR sequences, which take no column? An empty one is no color.
#[must_use]
pub fn is_sgr(text: &str) -> bool {
    text.split_inclusive('m').all(|part| {
        let params = part.strip_prefix("\x1b[").and_then(|part| part.strip_suffix('m'));
        params.is_some_and(|p| p.bytes().all(|b| b.is_ascii_digit() || b";:".contains(&b)))
    })
}

/// Ends the colors of a row.
pub const RESET: &str = "\x1b[0m";

/// Set by the `SIGWINCH` handler; `take_resize` reads and clears it.
static RESIZED: AtomicBool = AtomicBool::new(false);

/// Set by `wake`: a signal that the shell catches came in.
static SIGNALED: AtomicBool = AtomicBool::new(false);

/// The read and the write end of the pipe that the signal handlers write a byte to. The wait for
/// a key polls the read end, so a signal that comes just before the wait still ends it.
static WAKE: OnceLock<(OwnedFd, OwnedFd)> = OnceLock::new();

/// Writes the byte, which ends a poll of `wake_fd`. A full pipe already holds a wake-up, so the
/// error is dropped. Only a `write`, so it is safe in a signal handler.
pub fn poke() {
    if let Some((_, write)) = WAKE.get() {
        let _ = nix::unistd::write(write, &[1]);
    }
}

extern "C" fn on_resize(_: i32) {
    RESIZED.store(true, Ordering::Relaxed);
    poke();
}

/// Called by the handler of a signal that the shell catches: the wait for a key ends with
/// `Interrupted`. Only atomics and a `write`, so it is safe in a signal handler.
pub fn wake() {
    SIGNALED.store(true, Ordering::Relaxed);
    poke();
}

/// Makes the pipe, once. `high` moves an end to a number that scripts do not use.
///
/// # Errors
///
/// When there is no free descriptor.
pub fn open_wake(high: impl Fn(OwnedFd) -> io::Result<OwnedFd>) -> io::Result<()> {
    if WAKE.get().is_none() {
        let (read, write) = nix::unistd::pipe2(OFlag::O_CLOEXEC | OFlag::O_NONBLOCK)?;
        drop(WAKE.set((high(read)?, high(write)?)));
    }
    Ok(())
}

/// Sets up the pipe, and makes `SIGWINCH` wake the wait for a key, so that the editor draws again.
pub(crate) fn watch_resize(host: &dyn Host) -> io::Result<()> {
    open_wake(|end| host.high(end))?;
    // No SA_RESTART: a blocked read of a key must return.
    let action = SigAction::new(SigHandler::Handler(on_resize), SaFlags::empty(), SigSet::empty());
    #[expect(unsafe_code, reason = "sigaction() is unsafe because a handler can be any function")]
    // SAFETY: the handler only stores in an atomic and writes to a pipe, which are async-signal-safe.
    let _ = unsafe { sigaction(Signal::SIGWINCH, &action) };
    RESIZED.store(false, Ordering::Relaxed);
    SIGNALED.store(false, Ordering::Relaxed);
    drain();
    Ok(())
}

/// The read end of the pipe, once it is made.
#[must_use]
pub fn wake_fd() -> Option<BorrowedFd<'static>> {
    WAKE.get().map(|(read, _)| read.as_fd())
}

/// Is `fd` an end of the pipe?
#[must_use]
pub fn holds(fd: RawFd) -> bool {
    WAKE.get().is_some_and(|(read, write)| [read, write].iter().any(|end| end.as_raw_fd() == fd))
}

/// Empties the pipe.
pub fn drain() {
    if let Some(read) = wake_fd() {
        let mut buf = [0_u8; 64];
        while matches!(nix::unistd::read(read, &mut buf), Ok(1..)) {}
    }
}

/// Did a signal that the shell catches come in since the last call?
pub(crate) fn take_signal() -> bool {
    SIGNALED.swap(false, Ordering::Relaxed)
}

/// Did the terminal change its size since the last call?
pub(crate) fn take_resize() -> bool {
    RESIZED.swap(false, Ordering::Relaxed)
}

/// The columns and the rows of the terminal; 80 and 24 when they are not known.
#[must_use]
pub fn size() -> (usize, usize) {
    size_of(io::stdin().as_fd())
}

/// [`size`] of the terminal `terminal`.
#[must_use]
pub fn size_of(terminal: BorrowedFd<'_>) -> (usize, usize) {
    let mut size = nix::libc::winsize { ws_row: 0, ws_col: 0, ws_xpixel: 0, ws_ypixel: 0 };
    #[expect(unsafe_code, reason = "ioctl has no safe wrapper")]
    // SAFETY: TIOCGWINSZ writes one `winsize` through a valid pointer.
    let status =
        unsafe { nix::libc::ioctl(terminal.as_raw_fd(), nix::libc::TIOCGWINSZ, &mut size) };
    let known = |n: u16, other| if status == -1 || n == 0 { other } else { usize::from(n) };
    (known(size.ws_col, 80), known(size.ws_row, 24))
}

/// The columns of a character; a control character has none.
pub(crate) fn char_width(c: char) -> usize {
    c.width().unwrap_or(0)
}

/// The left and the right prompt.
pub(crate) type Pair<'a> = (&'a str, &'a str);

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

/// The columns of `text`, which is one row with no tab.
fn text_width(text: &str) -> usize {
    escapes(text).map(|(c, hidden)| if hidden { 0 } else { char_width(c) }).sum()
}

/// Ends the colors of the last row and starts a new row.
fn next_row(rows: &mut Vec<String>, paint: &mut &str) {
    if let Some(row) = rows.last_mut().filter(|_| !paint.is_empty()) {
        row.push_str(RESET);
    }
    *paint = "";
    rows.push(String::new());
}

/// Puts the prompt, the line and the suggestion `hint` after it in rows of `width` columns. `spans`
/// are the colors of the line in `theme`. The right prompt goes to the end of the first row, when
/// there is room for a blank before it. A newline starts a row, a character that does not fit goes to the
/// next row, and a row that is full is followed by a row, which holds the cursor when it is at the
/// end of the full row. A row that has a color ends with a reset.
fn layout(
    ((prompt, right), line, hint): (Pair<'_>, &str, &str),
    cursor: usize,
    width: usize,
    (spans, theme): (&[(Range<usize>, Style)], &Theme),
) -> Frame {
    let mut rows = vec![String::new()];
    let (mut col, mut at, mut span) = (0, (0, 0), 0);
    // The row was just started because the one before it is full: a newline now ends that row.
    let mut wrapped = false;
    // The color that is on in the last row.
    let mut paint = "";
    let chars = escapes(prompt)
        .map(|(c, hidden)| (None, c, hidden))
        .chain(line.char_indices().map(|(i, c)| (Some(i), c, false)))
        .chain(hint.char_indices().map(|(i, c)| (Some(line.len() + i), c, false)));
    for (i, c, hidden) in chars {
        let cols = match c {
            _ if hidden => 0,
            '\t' => 8 - col % 8,
            _ => char_width(c),
        };
        if cols > 0 && col > 0 && col + cols > width {
            next_row(&mut rows, &mut paint);
            col = 0;
        }
        if i == Some(cursor) {
            at = (rows.len() - 1, col);
        }
        let want = match i {
            Some(i) if i >= line.len() => Style::Suggestion.sgr(theme),
            Some(i) => {
                while spans.get(span).is_some_and(|(range, _)| range.end <= i) {
                    span += 1;
                }
                spans.get(span).filter(|(range, _)| range.start <= i).map_or("", |s| s.1.sgr(theme))
            }
            None => "",
        };
        // A mark that takes no column goes on the row that is full, not on the row after it.
        if wrapped && !hidden && c.width() == Some(0) {
            if let Some(full) = rows.len().checked_sub(2).and_then(|n| rows.get_mut(n)) {
                full.push(c);
            }
            continue;
        }
        let Some(row) = rows.last_mut() else { break };
        match c {
            '\n' => {
                if !wrapped {
                    next_row(&mut rows, &mut paint);
                }
                wrapped = false;
                col = 0;
            }
            // A control character that is not in an escape sequence has no shape.
            _ if !hidden && c != '\t' && c.width().is_none() => {}
            _ => {
                if want != paint {
                    row.push_str(if paint.is_empty() { "" } else { RESET });
                    row.push_str(want);
                    paint = want;
                }
                if c == '\t' {
                    row.extend(std::iter::repeat_n(' ', cols));
                } else {
                    row.push(c);
                }
                col += cols;
                // A hidden escape or a mark leaves the row as it is: a newline still ends it.
                wrapped &= cols == 0;
            }
        }
        if col >= width {
            next_row(&mut rows, &mut paint);
            col = 0;
            wrapped = true;
        }
    }
    if cursor == line.len() && hint.is_empty() {
        at = (rows.len() - 1, col);
    }
    if let Some(row) = rows.last_mut().filter(|_| !paint.is_empty()) {
        row.push_str(RESET);
    }
    if let Some(row) = rows.first_mut().filter(|_| !right.is_empty()) {
        let used = text_width(row) + text_width(right);
        if used < width {
            row.extend(std::iter::repeat_n(' ', width - used));
            // As in the left one, a control character that is not in an escape sequence has no shape.
            let shape = |&(c, hidden): &(char, bool)| hidden || c.width().is_some();
            row.extend(escapes(right).filter(shape).map(|(c, _)| c));
        }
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

    /// The colors of the line and the suggestion after it, for the next draw.
    spans: Vec<(Range<usize>, Style)>,
    hint: String,

    /// The menu below the line, when it is open.
    pub(crate) menu: Option<Menu>,

    /// The colors that are not the default ones.
    theme: Theme,
}

impl Screen {
    pub(crate) fn new(theme: Theme) -> Self {
        Self { theme, ..Self::default() }
    }

    /// Sets the colors and the suggestion that the next draws show.
    pub(crate) fn look(&mut self, spans: Vec<(Range<usize>, Style)>, hint: &str) {
        self.spans = spans;
        hint.clone_into(&mut self.hint);
    }

    /// Forgets the suggestion, so the next draw leaves it out. Tells whether there was one.
    pub(crate) fn drop_hint(&mut self) -> bool {
        !std::mem::take(&mut self.hint).is_empty()
    }

    /// Draws the prompt (the left and the right one) and the line again, and puts the terminal
    /// cursor at the byte `cursor`.
    pub(crate) fn draw(&mut self, prompt: Pair<'_>, line: &str, cursor: usize) -> io::Result<()> {
        write_err(self.render(prompt, line, cursor, size()).as_bytes())
    }

    /// The terminal has another width and wraps the old text again: goes to the top of it, where
    /// the new width puts it, clears down, and draws.
    pub(crate) fn resize(&mut self, prompt: Pair<'_>, line: &str, cursor: usize) -> io::Result<()> {
        let mut out = String::new();
        let look = (&*self.spans, &self.theme);
        let frame = layout((prompt, line, &self.hint), cursor, size().0, look);
        move_rows(&mut out, frame.cursor.0, 0);
        out.push_str("\r\x1b[J");
        write_err(out.as_bytes())?;
        self.rows.clear();
        self.row = 0;
        self.draw(prompt, line, cursor)
    }

    /// Moves below the last row and writes `text`, which ends the line.
    pub(crate) fn finish(&mut self, text: &[u8]) -> io::Result<()> {
        let mut out = String::new();
        move_rows(&mut out, self.row, self.rows.len().saturating_sub(1));
        out.push_str(&String::from_utf8_lossy(text));
        write_err(out.as_bytes())?;
        self.rows.clear();
        self.row = 0;
        Ok(())
    }

    /// The bytes that change the terminal from `self.rows` to the new rows: they start at the first
    /// row that differs and end with the cursor in place. The work is the size of the buffer for the
    /// layout and the size of the changed rows for the output.
    fn render(
        &mut self,
        prompt: Pair<'_>,
        line: &str,
        cursor: usize,
        (width, height): (usize, usize),
    ) -> String {
        let look = (&*self.spans, &self.theme);
        let mut new = layout((prompt, line, &self.hint), cursor, width, look);
        if let Some(menu) = &self.menu {
            let room = height.saturating_sub(new.rows.len());
            let colors = (Style::Description.sgr(&self.theme), Style::Chosen.sgr(&self.theme));
            new.rows.extend(menu.rows(width, room, colors));
        }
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

    /// A row that is full and then a newline is one row break, in the prompt and in the line.
    #[test]
    fn a_full_row_and_a_newline_make_one_break() {
        let theme = Theme::default();
        // (prompt, line, rows)
        let cases = [
            ("xxxx\n", "", 2),
            ("xxx\n", "", 2),
            ("xxxxx\n", "", 3),
            ("$ ", "xx\nb", 2),
            ("$ ", "xx\n\nb", 3),
            // An escape, a mark that takes no column, and a wide character that fills the row.
            ("\x1b[0mxxxx\x1b[0m\n", "", 2),
            ("xxxx\u{301}\n", "", 2),
            ("xx\u{65e5}\n", "", 2),
        ];
        for (prompt, line, rows) in cases {
            let colored = [(0..line.len(), Style::Command)];
            let frame = layout(((prompt, ""), line, ""), line.len(), 4, (&colored, &theme));
            assert_eq!(frame.rows.len(), rows, "{prompt:?} {line:?}: {:?}", frame.rows);
            // The mark stays on the full row.
            assert!(!frame.rows[1..].iter().any(|row| row.contains('\u{301}')), "{:?}", frame.rows);
        }
    }

    /// A key press on a buffer of 1,000 characters redraws in less than 16 ms.
    #[test]
    fn a_key_press_on_a_long_buffer_redraws_within_the_budget() {
        let mut line = "x\u{65e5}".repeat(500);
        let mut screen = Screen::default();
        // A color on every fifth character, and a suggestion after the line.
        let spans = (0..line.len()).step_by(5).map(|at| (at..at + 1, Style::Command)).collect();
        screen.look(spans, "suggestion");
        drop(screen.render(("$ ", "right"), &line, 500, (80, 24)));
        let start = std::time::Instant::now();
        for _ in 0..100 {
            line.insert(500, 'k');
            drop(screen.render(("$ ", "right"), &line, 501, (80, 24)));
        }
        let each = start.elapsed() / 100;
        eprintln!("redraw of a key press, 1,100 characters: {each:?}");
        assert!(each < std::time::Duration::from_millis(16), "{each:?}");
    }
}
