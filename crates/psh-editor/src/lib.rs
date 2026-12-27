//! The line editor of the interactive shell. It reads keys from standard input, which must
//! be a terminal, and draws on standard error, where the prompt goes (XCU 2.5.3).

mod keymap;
mod menu;
mod screen;
mod vi;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::io;
use std::ops::Range;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::time::{Duration, Instant};

use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use nix::sys::termios::{
    LocalFlags, OutputFlags, SetArg, Termios, cfmakeraw, tcgetattr, tcsetattr,
};

pub use keymap::Action;
use keymap::{apply, lookup, vertical, word_end};
use menu::Menu;
pub use menu::{push_fit, text_width};
pub use screen::{
    RESET, Style, Theme, drain, holds as holds_fd, is_sgr, open_wake, poke, size, size_of, wake,
    wake_fd,
};
use screen::{Screen, watch_resize};
use vi::Vi;

/// The completions of the word that starts at the byte `start` of the line.
#[derive(Debug, Default)]
pub struct Found {
    pub start: usize,

    /// The text for the word that all of `words` start with; empty when it adds nothing.
    pub shared: String,

    /// The sorted words, each with its description, which can be empty, and the text that the menu
    /// shows in place of the word.
    pub words: Vec<(String, String, Option<String>)>,
}

/// What the editor asks of the shell while a line is typed.
pub trait Host {
    /// The prompt to draw now.
    fn prompt(&self) -> &Prompt;

    fn theme(&self) -> Theme;

    /// Moves a descriptor of the editor to a number that commands do not use. It stays close-on-exec.
    ///
    /// # Errors
    ///
    /// No number is free.
    fn high(&self, fd: OwnedFd) -> io::Result<OwnedFd>;

    /// The descriptors that the wait for a key also polls.
    fn sources(&self) -> Vec<BorrowedFd<'_>>;

    /// The longest wait before the next `woke`.
    fn pause(&self) -> Option<Duration>;

    /// The wait ended, for `sources()[source]`, which can be read or is at its end, or for something
    /// else.
    fn woke(&mut self, source: Option<usize>) -> Woke;

    /// A signal that the shell catches came in, with the terminal in its old mode and after a
    /// newline. True: the prompt and the line come back. False: the line is discarded.
    fn signal(&mut self) -> bool;

    /// The colors of `line`: byte ranges in order, with no overlap. A part with no range has no color.
    fn highlight(&mut self, line: &str) -> Vec<(Range<usize>, Style)>;

    /// The older commands, oldest first. They stay the same while the editor reads a line.
    fn history(&self) -> &[String];

    /// The words that can replace `line[start..cursor]`.
    ///
    /// # Errors
    ///
    /// A message for the user, in place of the words.
    fn complete(&mut self, line: &str, cursor: usize) -> Result<Found, String>;

    /// What the user bound to the key with these bytes, `None` when nothing.
    fn bound(&mut self, key: &[u8]) -> Option<Bound>;

    /// Runs the function of a key bound to `Bound::Function`, with the terminal in its old mode.
    /// It may change the line and the byte index of the cursor, and sees the older commands.
    /// False: the shell ends or discards the line.
    fn call(&mut self, key: &[u8], edit: (&mut String, &mut usize)) -> bool;

    /// The abbreviation of the word that ends at `cursor`, as the start of the word and its
    /// replacement; asked before a Space or Enter ends the word.
    fn abbreviate(&mut self, line: &str, cursor: usize) -> Option<(usize, String)>;
}

/// What a key that the user bound does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    /// The action runs as if its own key was typed.
    Action(Action),

    /// The shell runs a function of the user.
    Function,
}

/// What a wake changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Woke {
    Same,

    /// The prompt is another one.
    Prompt,

    /// The wait ends as for a signal, so `signal` is called.
    Stop,
}

/// The prompt of one line. Escape sequences in it take no column.
#[derive(Debug, Default)]
pub struct Prompt {
    pub left: String,

    /// Drawn at the right edge of the first row, when there is room.
    pub right: String,

    /// After Enter, takes the place of both.
    pub transient: Option<String>,
}

/// What one call of `read` holds: the keys, the shell, whether the terminal takes colors and the
/// suggestion (not `dumb`, no `NO_COLOR`), and whether it has the kitty keyboard protocol.
struct Session<'a> {
    keymap: Keymap,
    host: &'a mut dyn Host,
    styled: bool,
    kitty: &'a mut bool,
    typed: &'a mut Vec<Key>,

    /// A text that no older command starts with, so none starts with a longer one; empty: not known.
    unmatched: String,
}

impl Session<'_> {
    /// The left and the right prompt of the shell, or the prompt `other` of a search.
    fn prompt<'a>(&'a self, other: Option<&'a str>) -> screen::Pair<'a> {
        let Prompt { left, right, .. } = self.host.prompt();
        other.map_or((left, right), |other| (other, ""))
    }

    /// Draws `line` with no suggestion, and with the transient prompt if there is one, and goes
    /// below it, so the scrollback shows what ran. `end` follows the line.
    fn accept(&self, screen: &mut Screen, line: &str, end: &[u8]) -> io::Result<()> {
        let Prompt { left, right, transient } = self.host.prompt();
        let prompt = transient.as_deref().map_or((left.as_str(), right.as_str()), |t| (t, ""));
        if screen.drop_hint() || transient.is_some() {
            screen.draw(prompt, line, line.len())?;
        }
        screen.finish(end)
    }
}

/// What the user gave at the prompt.
#[derive(Debug, PartialEq, Eq)]
pub enum Input {
    /// The line, without its newline.
    Line(String),

    /// `v` of vi mode: the line that runs is this one after an editor changed it.
    Edit(String),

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

thread_local! {
    /// The bytes of `push`, which the reads take before those of the terminal.
    static PUSHED: RefCell<VecDeque<u8>> = RefCell::default();
}

/// Types `bytes` for the next reads of the editor, after the ones that are not read yet and before
/// the keys of the terminal.
pub fn push(bytes: &[u8]) {
    PUSHED.with_borrow_mut(|pushed| pushed.extend(bytes));
}

fn has_pushed() -> bool {
    PUSHED.with_borrow(|pushed| !pushed.is_empty())
}

/// Reads one line at a time from the terminal.
#[derive(Debug, Default)]
pub struct Editor {
    /// The text that the last kill took out, which Ctrl-Y puts back.
    kill: String,

    /// Whether the terminal has the kitty keyboard protocol; `None` until the first prompt asks.
    kitty: Option<bool>,

    /// Keys typed while the terminal was asked for the protocol, the last one first: the next
    /// reads take them.
    typed: Vec<Key>,

    /// What the vi commands repeat on a later line.
    vi: Vi,
}

impl Editor {
    /// Writes the prompt and reads one line. The terminal is in raw mode only while this waits for a
    /// key. `host` gets the signals, and gives the prompt, the colors, the completions and the older
    /// commands for Up, Down, Ctrl-R and the suggestion. `keymap` gives the keys for this line.
    ///
    /// # Errors
    ///
    /// The terminal can not be read, written or put in raw mode.
    pub fn read(&mut self, keymap: Keymap, host: &mut dyn Host) -> io::Result<Input> {
        watch_resize(host)?;
        // `dumb` is a terminal that has no escape sequences.
        let styled = std::env::var_os("TERM").is_some_and(|term| term != "dumb");
        if self.kitty.is_none() {
            let _raw = Raw::enter(false)?;
            let (kitty, keys) = if styled { query_kitty()? } else { (false, Vec::new()) };
            // shortcut: a key that a foreground command should read is read here, so a command that
            // starts before the editor has read its keys never gets them; fix with a tty push-back.
            self.typed = keys;
            self.kitty = Some(kitty);
        }
        let Self { kill, vi, typed, kitty, .. } = self;
        let kitty = kitty.get_or_insert(false);
        let no_color = std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty());
        let styled = styled && !no_color;
        let mut session = Session { keymap, host, styled, kitty, typed, unmatched: String::new() };
        let (mut line, mut cursor) = (String::new(), 0);
        loop {
            // The prompt goes out in raw mode: a key typed after it is never echoed or taken by
            // the old mode.
            let raw = Raw::enter(*session.kitty)?;
            let mut screen = Screen::new(session.host.theme());
            match edit(&mut screen, &mut session, (&mut line, &mut cursor), kill, vi, &raw) {
                Err(err) if err.kind() == io::ErrorKind::Interrupted => {
                    session.accept(&mut screen, &line, b"\n")?;
                    drop(raw);
                    if !session.host.signal() {
                        return Ok(Input::Interrupt);
                    }
                }
                Err(err) if err.kind() == io::ErrorKind::UnexpectedEof => return Ok(Input::Eof),
                result => return result,
            }
        }
    }
}

/// The newest older command that starts with `line`, less `line`; nothing unless the cursor is at
/// the end of a one-line buffer. `unmatched` is the one of `Session`.
fn hint<'a>(history: &'a [String], line: &str, cursor: usize, unmatched: &mut String) -> &'a str {
    if line.is_empty() || cursor != line.len() || line.contains('\n') {
        return "";
    }
    if !unmatched.is_empty() && line.starts_with(&*unmatched) {
        return "";
    }
    let rest = history.iter().rev().filter_map(|old| old.strip_prefix(line));
    let found = rest.filter(|rest| !rest.contains('\n')).find(|rest| !rest.is_empty());
    if found.is_none() {
        line.clone_into(unmatched);
    }
    found.unwrap_or_default()
}

/// Right and End take all of the suggestion `hint`, Alt-F one word of it.
fn accept(action: Action, hint: &str, line: &mut String, cursor: &mut usize) {
    let end = if action == Action::ForwardWord {
        word_end(hint, 0, char::is_alphanumeric)
    } else {
        hint.len()
    };
    line.push_str(hint.get(..end).unwrap_or(hint));
    *cursor = line.len();
}

/// Draws the line with its colors and its suggestion.
fn show(
    screen: &mut Screen,
    session: &mut Session<'_>,
    line: &str,
    cursor: usize,
) -> io::Result<()> {
    if session.styled {
        let spans = session.host.highlight(line);
        screen.look(spans, hint(session.host.history(), line, cursor, &mut session.unmatched));
    }
    screen.draw(session.prompt(None), line, cursor)
}

/// Replaces the word that ends at `end` by its abbreviation, when it has one.
fn abbreviate(host: &mut dyn Host, line: &mut String, cursor: &mut usize, end: usize) {
    if let Some((start, text)) = host.abbreviate(line, end) {
        line.replace_range(start..end, &text);
        *cursor = (*cursor + text.len()).saturating_sub(end - start);
    }
}

/// Tab: replaces the word before the cursor by the longest text that all completions share, and
/// opens the menu when there are many.
fn complete(
    screen: &mut Screen,
    session: &mut Session<'_>,
    (line, cursor): (&mut String, &mut usize),
) -> io::Result<()> {
    let found = {
        let _signals = Signals::enter(*session.kitty)?;
        session.host.complete(line, *cursor)
    };
    let Found { start, shared, words } = match found {
        Ok(found) => found,
        Err(message) => return screen.finish(format!("\n{message}\n").as_bytes()),
    };
    if !shared.is_empty() {
        line.replace_range(start..*cursor, &shared);
        *cursor = start + shared.len();
    }
    if words.len() > 1 {
        let typed = line.get(start..*cursor).unwrap_or_default().to_owned();
        screen.menu =
            Some(Menu { place: start..*cursor, typed, found: words, chosen: None, search: None });
    }
    Ok(())
}

/// Gives `key` to the menu, if it is open. Tab, Shift-Tab, Ctrl-N, Ctrl-P and the arrows choose a
/// match, which shows in the line at once; Ctrl-S starts a search, where text filters the matches.
/// Enter keeps the chosen match, ESC and Ctrl-C put the typed word back, and both close the menu. Any
/// other key closes it too and is given back.
fn menu_key(
    screen: &mut Screen,
    session: &mut Session<'_>,
    key: Key,
    (line, cursor): (&mut String, &mut usize),
) -> io::Result<Option<Key>> {
    let Some(mut menu) = screen.menu.take() else { return Ok(Some(key)) };
    let bytes = if let Key::Seq(bytes) = &key { bytes.as_slice() } else { b"" };
    // The list runs down the columns: Down and Up are one match, Right and Left one column.
    let (mut open, mut sideways) = (true, false);
    let forward = match bytes {
        b"\t" | b"\x1b[B" | b"\x1bOB" | b"\x0e" => Some(true),
        b"\x1b[Z" | b"\x1b[A" | b"\x1bOA" | b"\x10" => Some(false),
        b"\x1b[C" | b"\x1bOC" => {
            sideways = true;
            Some(true)
        }
        b"\x1b[D" | b"\x1bOD" => {
            sideways = true;
            Some(false)
        }
        _ => None,
    };
    let mut rest = None;
    if let Some(forward) = forward {
        if sideways {
            menu.sideways(forward, size().0);
        } else {
            menu.step(forward);
        }
        menu.put(line, cursor);
    } else if bytes == b"\x13" && menu.search.is_none() {
        menu.search = Some((String::new(), menu.found.clone()));
    } else if let (Some(_), Key::Text(text) | Key::Paste(text)) = (&menu.search, &key) {
        menu.filter(|filter| filter.push_str(&text.replace('\n', " ")));
        menu.put(line, cursor);
    } else if let (Some(_), b"\x7f" | b"\x08") = (&menu.search, bytes) {
        menu.filter(|filter| _ = filter.pop());
        menu.put(line, cursor);
    } else {
        open = false;
        match bytes {
            b"\x1b" | b"\x03" => menu.restore(line, cursor),
            b"\r" | b"\n" if menu.chosen.is_some() => {}
            _ => rest = Some(key),
        }
    }
    if open {
        screen.menu = Some(menu);
    }
    show(screen, session, line, *cursor)?;
    Ok(rest)
}

/// The action of `key`; text and vi commands change `line` here. In vi mode, ESC and the key typed at
/// once are two keys: the second waits in `pending`.
fn decode(
    key: Key,
    vi: Option<&mut Vi>,
    pending: &mut Option<Key>,
    (line, cursor): (&mut String, &mut usize),
    kill: &mut String,
) -> Option<Action> {
    match (key, vi) {
        (Key::Paste(text), vi) => {
            // In vi command mode the text goes in after the cursor character.
            if vi.is_some_and(|vi| vi.in_command_mode())
                && let Some(c) = line.get(*cursor..).and_then(|rest| rest.chars().next())
            {
                *cursor += c.len_utf8();
            }
            line.insert_str(*cursor, &text);
            *cursor += text.len();
            None
        }
        (Key::Text(text), Some(vi)) if vi.in_command_mode() => {
            text.chars().next().and_then(|c| vi.command(c, line, cursor, kill))
        }
        // Backspace is a command, not the key of the emacs table that deletes.
        (Key::Seq(bytes), Some(vi)) if vi.in_command_mode() && (bytes == [8] || bytes == [127]) => {
            vi.command('\x08', line, cursor, kill)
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
            *pending = Some(match byte {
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
    }
}

/// What a key is, after the bindings of the user.
enum Pressed {
    /// Not bound: the tables decide.
    Plain(Key),

    /// Bound to an action.
    Action(Action),

    /// Bound to a function, which ran and may have changed the line; the line is drawn again.
    Called,

    /// The function asked to end the line: the shell ends or discards it.
    Leave,
}

/// Looks `key` up in the bindings of the user and runs the function of a binding. The function runs
/// on a fresh line with the terminal in its old mode, so that it can run a full-screen program; the
/// caller draws the prompt again.
fn press(
    screen: &mut Screen,
    session: &mut Session<'_>,
    raw: &Raw,
    key: Key,
    (line, cursor): (&mut String, &mut usize),
) -> io::Result<Pressed> {
    let Key::Seq(bytes) = &key else {
        return Ok(Pressed::Plain(key));
    };
    match session.host.bound(&bind_form(bytes)) {
        None => Ok(Pressed::Plain(key)),
        Some(Bound::Action(action)) => Ok(Pressed::Action(action)),
        Some(Bound::Function) => {
            screen.finish(b"\n")?;
            if !raw.suspend(|| session.host.call(&bind_form(bytes), (line, cursor)))? {
                return Ok(Pressed::Leave);
            }
            *screen = Screen::default();
            show(screen, session, line, *cursor)?;
            Ok(Pressed::Called)
        }
    }
}

/// The one form of a key that `psh.bind` names: the CSI form of an SS3 key (`ESC O A` is `ESC [ A`),
/// and the control byte of Ctrl-H, Ctrl-I and Ctrl-M, which the kitty protocol keeps apart.
fn bind_form(key: &[u8]) -> Vec<u8> {
    match key {
        [0x1b, b'O', code] => vec![0x1b, b'[', *code],
        b"\x1b[104;5u" => vec![8],
        b"\x1b[105;5u" => vec![9],
        b"\x1b[109;5u" => vec![13],
        _ => key.to_vec(),
    }
}

/// Does the command `at` count for the search of `draft`: it holds the text, is not the text itself, and
/// no newer command is equal to it. Every command counts for an empty draft.
fn holds(history: &[String], at: usize, draft: &str) -> bool {
    let Some(command) = history.get(at) else { return false };
    draft.is_empty()
        || command.contains(draft)
            && command != draft
            && history.get(at + 1..).is_some_and(|newer| !newer.contains(command))
}

/// Up or Down: the line above or below in the buffer, else the older or newer command of `history`.
/// `at` is the place in it (its length: none) and `draft` the line that was being typed. With a draft,
/// only the commands that hold it count, as fish does.
fn step(
    up: bool,
    history: &[String],
    (at, draft): (&mut usize, &mut String),
    (line, cursor): (&mut String, &mut usize),
) {
    if let Some(to) = vertical(line, *cursor, up) {
        *cursor = to;
    } else if up && *at > 0 {
        if *at == history.len() {
            draft.clone_from(line);
        }
        if let Some(to) = (0..*at).rev().find(|&to| holds(history, to, draft)) {
            *at = to;
            recall(history.get(*at), line, cursor);
        }
    } else if !up && *at < history.len() {
        *at =
            (*at + 1..history.len()).find(|&to| holds(history, to, draft)).unwrap_or(history.len());
        recall(history.get(*at).or(Some(&*draft)), line, cursor);
    }
}

/// Edits `line` after the prompt until Enter, Ctrl-C or Ctrl-D on an empty line.
fn edit(
    screen: &mut Screen,
    session: &mut Session<'_>,
    (line, cursor): (&mut String, &mut usize),
    kill: &mut String,
    vi: &mut Vi,
    raw: &Raw,
) -> io::Result<Input> {
    vi.start();
    let mut vi = (session.keymap == Keymap::Vi).then_some(vi);
    show(screen, session, line, *cursor)?;
    // The key after an ESC that vi mode took apart.
    let mut pending = None;
    // The place in `history` (its length: none) and the line being typed, which Down gives back.
    let (mut at, mut draft) = (session.host.history().len(), String::new());
    loop {
        let key =
            pending.take().map_or_else(|| next_key(screen, session, None, line, *cursor), Ok)?;
        let Some(key) = menu_key(screen, session, key, (line, cursor))? else { continue };
        let action = match press(screen, session, raw, key, (line, cursor))? {
            Pressed::Plain(key) => {
                let typing = vi.as_ref().is_none_or(|vi| !vi.in_command_mode());
                if typing && matches!(&key, Key::Text(text) if text == " ") {
                    abbreviate(session.host, line, cursor, *cursor);
                }
                decode(key, vi.as_deref_mut(), &mut pending, (line, cursor), kill)
            }
            Pressed::Action(action) => Some(action),
            Pressed::Called => continue,
            Pressed::Leave => return Ok(Input::Interrupt),
        };
        let hint = if session.styled {
            hint(session.host.history(), line, *cursor, &mut session.unmatched)
        } else {
            ""
        };
        match action {
            Some(Action::AcceptLine) => {
                abbreviate(session.host, line, cursor, line.len());
                // The text of an insert command ends here too.
                if let Some(vi) = vi {
                    vi.escape(line, cursor);
                }
                session.accept(screen, line, b"\n")?;
                return Ok(Input::Line(std::mem::take(line)));
            }
            Some(Action::Interrupt) => {
                session.accept(screen, line, b"^C\n")?;
                return Ok(Input::Interrupt);
            }
            Some(Action::EndOfFile) if line.is_empty() => {
                screen.finish(b"\n")?;
                return Ok(Input::Eof);
            }
            Some(Action::Complete) => complete(screen, session, (line, cursor))?,
            Some(action @ (Action::ForwardChar | Action::EndOfLine | Action::ForwardWord))
                if !hint.is_empty() =>
            {
                accept(action, hint, line, cursor);
            }
            Some(Action::ReverseSearch) => {
                if let Some(text) = search(screen, session, line, cursor)? {
                    session.accept(screen, &text, b"\n")?;
                    return Ok(Input::Line(text));
                }
            }
            Some(Action::ClearScreen) => {
                screen.finish(b"\x1b[H\x1b[2J")?;
            }
            Some(action @ (Action::UpLineOrHistory | Action::DownLineOrHistory)) => {
                let up = action == Action::UpLineOrHistory;
                step(up, session.host.history(), (&mut at, &mut draft), (line, cursor));
            }
            Some(
                action @ (Action::ViSearch | Action::ViSearchAgain | Action::ViRevSearchAgain),
            ) => {
                if let Some(vi) = vi.as_deref_mut()
                    && (action != Action::ViSearch || vi_search(screen, session, &mut vi.query)?)
                    && let history = session.host.history()
                    && let Some(found) =
                        find(history, at, &vi.query, action == Action::ViRevSearchAgain)
                {
                    if at == history.len() {
                        draft.clone_from(line);
                    }
                    at = found;
                    recall(history.get(at), line, cursor);
                }
            }
            Some(Action::ViEditCommand) => {
                let history = session.host.history();
                if let Some(text) = vi.as_deref_mut().and_then(|vi| vi.edited(line, history)) {
                    screen.finish(b"\n")?;
                    return Ok(Input::Edit(text));
                }
            }
            Some(action) => apply(action, line, cursor, kill),
            None => {}
        }
        if vi.as_ref().is_some_and(|vi| vi.in_command_mode()) {
            vi::clamp(line, cursor);
        }
        show(screen, session, line, *cursor)?;
    }
}

/// `/` of vi mode: reads a text into `query`; an empty one leaves the old. Enter ends the text and
/// gives true; any other control key gives false.
fn vi_search(
    screen: &mut Screen,
    session: &mut Session<'_>,
    query: &mut String,
) -> io::Result<bool> {
    let mut typed = String::new();
    screen.look(Vec::new(), "");
    loop {
        screen.draw(("/", ""), &typed, typed.len())?;
        match next_key(screen, session, Some("/"), &typed, typed.len())? {
            Key::Text(text) | Key::Paste(text) => typed.push_str(&text.replace('\n', " ")),
            Key::Seq(key) => match key.as_slice() {
                [0x08 | 0x7f] => drop(typed.pop()),
                [b'\r' | b'\n'] => break,
                _ => return Ok(false),
            },
        }
    }
    if !typed.is_empty() {
        *query = typed;
    }
    Ok(true)
}

/// The command of `history` nearest to `at` that holds `query`, before it or (`forward`) after it.
fn find(history: &[String], at: usize, query: &str, forward: bool) -> Option<usize> {
    let hit = |command: &String| !query.is_empty() && command.contains(query);
    if forward {
        Some(at + 1 + history.get(at + 1..)?.iter().position(hit)?)
    } else {
        history.get(..at)?.iter().rposition(hit)
    }
}

/// Puts `text` in the line, with the cursor at its end.
fn recall(text: Option<&String>, line: &mut String, cursor: &mut usize) {
    line.clone_from(text.unwrap_or(&String::new()));
    *cursor = line.len();
}

/// Ctrl-R: searches the history back for the text typed. Enter gives the line to run; Ctrl-G and
/// Ctrl-C leave the search and keep `line`; another control key keeps the match in `line`.
fn search(
    screen: &mut Screen,
    session: &mut Session<'_>,
    line: &mut String,
    cursor: &mut usize,
) -> io::Result<Option<String>> {
    let count = session.host.history().len();
    let (saved, mut query, mut found) = ((line.clone(), *cursor), String::new(), count);
    screen.look(Vec::new(), "");
    loop {
        let shown = session.host.history().get(found).cloned().unwrap_or_default();
        let shown = shown.as_str();
        let prompt = format!("(reverse-i-search)`{query}': ");
        screen.draw((&prompt, ""), shown, shown.len())?;
        // The search goes back from here: after the match for a typed key, before it for Ctrl-R.
        let mut from = count;
        match next_key(screen, session, Some(&prompt), shown, shown.len())? {
            Key::Text(text) | Key::Paste(text) => {
                query.push_str(&text.replace('\n', " "));
                from = if found < count { found + 1 } else { from };
            }
            Key::Seq(key) => match key.as_slice() {
                [0x12] if found < count => from = found,
                [0x07 | 0x03] => {
                    (*line, *cursor) = saved;
                    return Ok(None);
                }
                [0x08 | 0x7f] => drop(query.pop()),
                [0x12] => {}
                other => {
                    if found < count {
                        recall(session.host.history().get(found), line, cursor);
                    }
                    // Enter runs the match, as in bash.
                    return Ok((other == b"\r" || other == b"\n").then(|| line.clone()));
                }
            },
        }
        let old = session.host.history().get(..from);
        let hit = old.and_then(|old| old.iter().rposition(|c| c.contains(&query)));
        found = if query.is_empty() { count } else { hit.unwrap_or(count) };
    }
}

/// The terminal in raw mode; the old mode comes back on drop, also when a panic unwinds. With
/// `kitty`, the keyboard flags are pushed on entry and popped on drop.
struct Raw(Termios, bool);

thread_local! {
    /// What `Raw` puts back, for an end that drops nothing.
    static COOKED: RefCell<Option<(Termios, bool)>> = const { RefCell::new(None) };
}

/// Puts back the mode that the terminal had before the editor reads, for a process that ends at once. It
/// allocates nothing.
pub fn restore_terminal() {
    if let Some((old, kitty)) = COOKED.take() {
        drop(Raw(old, kitty));
    }
}

/// For the child of a fork: the terminal is the editor's of the parent.
pub fn forget_terminal() {
    COOKED.set(None);
}

impl Raw {
    fn enter(kitty: bool) -> io::Result<Self> {
        let old = tcgetattr(io::stdin())?;
        let mut raw = old.clone();
        cfmakeraw(&mut raw);
        // Output keeps its processing, so that a newline of the prompt starts a line.
        raw.output_flags.insert(OutputFlags::OPOST);
        // TCSADRAIN, not TCSAFLUSH: keys typed ahead stay for the next read.
        COOKED.set(Some((old.clone(), kitty)));
        tcsetattr(io::stdin(), SetArg::TCSADRAIN, &raw)?;
        screen::write_err(PASTE_ON)?;
        if kitty {
            // Flag 1: keys that are ambiguous in the legacy encoding come as `CSI code ; mods u`.
            screen::write_err(b"\x1b[>1u")?;
        }
        Ok(Self(old, kitty))
    }
}

impl Raw {
    /// Runs `f` with the old mode of the terminal, then puts the raw mode back.
    fn suspend<T>(&self, f: impl FnOnce() -> T) -> io::Result<T> {
        let raw = tcgetattr(io::stdin())?;
        if self.1 {
            screen::write_err(b"\x1b[<u")?;
        }
        screen::write_err(PASTE_OFF)?;
        tcsetattr(io::stdin(), SetArg::TCSADRAIN, &self.0)?;
        let out = f();
        tcsetattr(io::stdin(), SetArg::TCSADRAIN, &raw)?;
        screen::write_err(PASTE_ON)?;
        if self.1 {
            screen::write_err(b"\x1b[>1u")?;
        }
        Ok(out)
    }
}

impl Drop for Raw {
    fn drop(&mut self) {
        // A terminal that can not be set back has nothing else to try.
        if self.1 {
            drop(screen::write_err(b"\x1b[<u"));
        }
        drop(screen::write_err(PASTE_OFF));
        let _ = tcsetattr(io::stdin(), SetArg::TCSADRAIN, &self.0);
        forget_terminal();
    }
}

/// Bracketed paste on and off: a paste comes as one `Key::Paste`, so that it never runs as keys.
const PASTE_ON: &[u8] = b"\x1b[?2004h";
const PASTE_OFF: &[u8] = b"\x1b[?2004l";

/// The terminal in raw mode where Ctrl-C gives SIGINT: a completion can wait for a command or loop.
/// Raw mode comes back on drop.
struct Signals(Termios, bool);

impl Signals {
    fn enter(kitty: bool) -> io::Result<Self> {
        let raw = tcgetattr(io::stdin())?;
        let mut mode = raw.clone();
        mode.local_flags.insert(LocalFlags::ISIG);
        if kitty {
            // Flags 0: the terminal sends the byte of Ctrl-C, whatever the flags were before.
            screen::write_err(b"\x1b[>0u")?;
        }
        let signals = Self(raw, kitty);
        tcsetattr(io::stdin(), SetArg::TCSADRAIN, &mode)?;
        Ok(signals)
    }
}

impl Drop for Signals {
    fn drop(&mut self) {
        // A terminal that can not be set back has nothing else to try.
        let _ = tcsetattr(io::stdin(), SetArg::TCSADRAIN, &self.0);
        if self.1 {
            drop(screen::write_err(b"\x1b[<u"));
        }
    }
}

/// A key as the terminal sends it.
#[derive(Debug)]
enum Key {
    /// Characters to insert.
    Text(String),

    /// The bytes of a control key, an Alt key or a sequence of keys such as an arrow.
    Seq(Vec<u8>),

    /// A bracketed paste: text with `\n` for line ends and no other control byte, to insert as it is.
    Paste(String),
}

/// How long a lone ESC waits for the rest of a sequence, in milliseconds.
const ESC_WAIT: u8 = 50;

/// Reads a key. A resize of the terminal or a new prompt draws the prompt (`other`, if given),
/// `line` and `cursor` again and waits for the key. A signal that the shell catches gives
/// `Interrupted`.
fn next_key(
    screen: &mut Screen,
    session: &mut Session<'_>,
    other: Option<&str>,
    line: &str,
    cursor: usize,
) -> io::Result<Key> {
    if let Some(key) = session.typed.pop() {
        return Ok(key);
    }
    if has_pushed() {
        return read_key(None);
    }
    let pipe = wake_fd().ok_or_else(|| io::Error::other("the wake-up pipe is not set"))?;
    loop {
        if screen::take_resize() {
            screen.resize(session.prompt(other), line, cursor)?;
        }
        let stdin = io::stdin();
        let fds = [stdin.as_fd(), pipe].into_iter().chain(session.host.sources());
        let mut fds: Vec<_> = fds.map(|fd| PollFd::new(fd, PollFlags::POLLIN)).collect();
        // A signal during the wait leaves a byte in the pipe, which the next round sees.
        let pause = session.host.pause().map(PollTimeout::try_from);
        match poll(&mut fds, pause.map_or(PollTimeout::NONE, |p| p.unwrap_or(PollTimeout::MAX))) {
            Ok(_) | Err(nix::errno::Errno::EINTR) => {}
            Err(err) => return Err(err.into()),
        }
        let ready = |fd: &PollFd<'_>| fd.revents().is_some_and(|r| !r.is_empty());
        let [key, signal] = [0, 1].map(|n| fds.get(n).is_some_and(ready));
        let source = fds.iter().skip(2).position(ready);
        match session.host.woke(source) {
            Woke::Same => {}
            Woke::Prompt => screen.draw(session.prompt(other), line, cursor)?,
            Woke::Stop => return Err(io::ErrorKind::Interrupted.into()),
        }
        if signal {
            drain();
            if screen::take_signal() {
                return Err(io::ErrorKind::Interrupted.into());
            }
        } else if key {
            let read = read_key(None)?;
            // An answer of the terminal to `query_kitty` that came after its wait is not a key. A
            // late kitty answer turns the protocol on: the flags are pushed at the next prompt.
            match answer(&read) {
                None => return Ok(read),
                Some(b'u') => *session.kitty = true,
                Some(_) => {}
            }
        }
    }
}

/// The final byte of `key` when it is an answer of the terminal (`CSI ? ... final`), complete or not.
fn answer(key: &Key) -> Option<u8> {
    match key {
        Key::Seq(bytes) if bytes.starts_with(b"\x1b[?") => bytes.last().copied(),
        Key::Text(_) | Key::Seq(_) | Key::Paste(_) => None,
    }
}

/// Asks the terminal for the kitty keyboard flags (`CSI ? u`), then for its device attributes
/// (`CSI c`), which every common terminal answers: the answer of `CSI c` ends the wait, so a
/// terminal without the protocol costs no time. The whole query has `ESC_WAIT` ms, for a terminal
/// that answers nothing or part of an answer. Gives whether the protocol answered, and the keys
/// typed in the wait, the last first.
fn query_kitty() -> io::Result<(bool, Vec<Key>)> {
    screen::write_err(b"\x1b[?u\x1b[c")?;
    let deadline = Instant::now() + Duration::from_millis(ESC_WAIT.into());
    let (mut kitty, mut typed) = (false, Vec::new());
    while Instant::now() < deadline {
        // A resize in the wait is not an end of the shell: the first prompt draws at the new size.
        let key = match poll_stdin(wait_ms(Some(deadline))) {
            Ok(true) => read_key(Some(deadline)),
            Ok(false) => break,
            Err(err) => Err(err),
        };
        let key = match key {
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            key => key?,
        };
        match answer(&key) {
            Some(b'c') => break,
            Some(b'u') => kitty = true,
            Some(_) => {}
            None => typed.push(key),
        }
    }
    typed.reverse();
    Ok((kitty, typed))
}

/// The milliseconds to wait for a byte: `ESC_WAIT`, or what is left until `deadline`.
fn wait_ms(deadline: Option<Instant>) -> u8 {
    deadline.map_or(ESC_WAIT, |at| {
        u8::try_from(at.saturating_duration_since(Instant::now()).as_millis())
            .map_or(ESC_WAIT, |ms| ms.min(ESC_WAIT))
    })
}

/// Turns the kitty key `CSI code ; mods u` into the key that the legacy encoding gives, so that
/// the keymaps have one table. Ctrl with Tab, Enter, Backspace or Esc as a letter has no legacy
/// key: it stays as it came and no keymap binds it.
fn kitty_key(seq: &[u8]) -> Option<Key> {
    let params = std::str::from_utf8(seq.strip_prefix(b"\x1b[")?.strip_suffix(b"u")?).ok()?;
    let (code, mods) = params.split_once(';').unwrap_or((params, "1"));
    let c = char::from_u32(code.split(':').next()?.parse().ok()?)?;
    let mods = mods.split(':').next()?.parse::<u32>().ok()?.saturating_sub(1);
    if (c, mods) == ('\t', 1) {
        return Some(Key::Seq(b"\x1b[Z".to_vec()));
    }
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

/// Reads the bytes of one key. After `deadline`, a sequence that is not complete is the key as it is.
fn read_key(deadline: Option<Instant>) -> io::Result<Key> {
    let lead = read_byte()?;
    if lead != 0x1b {
        return Ok(match lead {
            0x20..=0x7e | 0x80.. => Key::Text(utf8(lead)?.unwrap_or_default()),
            control => Key::Seq(vec![control]),
        });
    }
    let mut key = vec![lead];
    // ESC alone is the key; Alt and the sequences of arrows send the next byte at once.
    if !poll_stdin(wait_ms(deadline))? {
        return Ok(Key::Seq(key));
    }
    key.push(read_byte()?);
    if matches!(key.last(), Some(b'[' | b'O')) {
        // The parameters, then the final byte.
        loop {
            if deadline.is_some() && !poll_stdin(wait_ms(deadline))? {
                return Ok(Key::Seq(key));
            }
            let byte = read_byte()?;
            key.push(byte);
            if (0x40..=0x7e).contains(&byte) {
                break;
            }
        }
    }
    if key == b"\x1b[200~" {
        return read_paste();
    }
    let key = strip_locks(key);
    Ok(kitty_key(&key).unwrap_or(Key::Seq(key)))
}

/// Drops Caps Lock and Num Lock (bits 64 and 128) from the modifiers of `CSI params ; mods final`, as
/// the kitty protocol asks: Ghostty sends Up with Num Lock on as `CSI 1;129A`. With no modifier left
/// the key takes its legacy form (`CSI A`, `CSI 3~`, `CSI 97u`), which the keymaps know.
fn strip_locks(key: Vec<u8>) -> Vec<u8> {
    let Some((&last, params)) = key.strip_prefix(b"\x1b[").and_then(<[u8]>::split_last) else {
        return key;
    };
    let Some((code, rest)) = std::str::from_utf8(params).ok().and_then(|p| p.split_once(';'))
    else {
        return key;
    };
    let (mods, event) = rest.split_once(':').map_or((rest, None), |(m, e)| (m, Some(e)));
    let Ok(mods) = mods.parse::<u32>() else { return key };
    let bits = mods.saturating_sub(1) & !(64 | 128);
    let kept = match (bits, event) {
        (0, None) if code == "1" && !matches!(last, b'u' | b'~') => String::new(),
        (0, None) => code.to_owned(),
        (_, None) => format!("{code};{}", bits + 1),
        (_, Some(event)) => format!("{code};{}:{event}", bits + 1),
    };
    [b"\x1b[", kept.as_bytes(), &[last]].concat()
}

/// Reads a paste up to `ESC [ 201 ~`. Line ends become `\n`, other control bytes are dropped, and
/// the newlines at the end go, so that the paste does not run by itself.
fn read_paste() -> io::Result<Key> {
    const END: &[u8] = b"\x1b[201~";
    let mut bytes = Vec::new();
    while !bytes.ends_with(END) {
        bytes.push(read_byte()?);
    }
    bytes.truncate(bytes.len() - END.len());
    let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n").replace('\r', "\n");
    let text: String =
        text.chars().filter(|&c| c == '\n' || c == '\t' || !c.is_control()).collect();
    Ok(Key::Paste(text.trim_end_matches('\n').to_owned()))
}

/// Waits up to `ms` milliseconds for a byte on the terminal. Gives true when one can be read.
fn poll_stdin(ms: u8) -> io::Result<bool> {
    if has_pushed() {
        return Ok(true);
    }
    let stdin = io::stdin();
    let mut fds = [PollFd::new(stdin.as_fd(), PollFlags::POLLIN)];
    Ok(poll(&mut fds, PollTimeout::from(ms))? > 0)
}

/// Reads one byte with no buffer, so that a command that runs next gets the keys after its line.
/// A caught signal gives `Interrupted`, the end of input `UnexpectedEof`.
fn read_byte() -> io::Result<u8> {
    if let Some(byte) = PUSHED.with_borrow_mut(VecDeque::pop_front) {
        return Ok(byte);
    }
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

#[cfg(test)]
mod tests {
    use super::{hint, strip_locks};

    /// After a text with no suggestion, a longer one does not look at the history: these see one that
    /// has a match only then. Each other text looks.
    #[test]
    fn a_longer_text_than_one_with_no_suggestion_is_not_looked_up() {
        let old = ["git zap", "gi\nt", "zq", "zoo"].map(str::to_owned);
        let mut unmatched = String::new();
        for (history, line, want, left) in [
            (&old[..], "g", "it zap", ""),
            // A match with a newline in its rest, or with no rest, is none.
            (&old[1..], "gi", "", "gi"),
            (&old, "git", "", "gi"),
            (&old, "g", "it zap", "gi"),
            (&old, "zq", "", "zq"),
            (&old, "z", "oo", "zq"),
            (&old, "zo", "o", "zq"),
        ] {
            assert_eq!(hint(history, line, line.len(), &mut unmatched), want, "{line}");
            assert_eq!(unmatched, left, "{line}");
        }
        // A cursor inside the line asks for nothing, so it proves nothing.
        assert_eq!(hint(&old, "zz", 1, &mut unmatched), "");
        assert_eq!(unmatched, "zq");
    }

    #[test]
    fn lock_modifiers_are_dropped() {
        let cases: [(&[u8], &[u8]); 8] = [
            (b"\x1b[1;129A", b"\x1b[A"),    // Up, Num Lock (Ghostty)
            (b"\x1b[1;65D", b"\x1b[D"),     // Left, Caps Lock
            (b"\x1b[1;1A", b"\x1b[A"),      // Up, no modifier spelled out
            (b"\x1b[3;129~", b"\x1b[3~"),   // Delete, Num Lock
            (b"\x1b[1;133C", b"\x1b[1;5C"), // Ctrl-Right, Num Lock: Ctrl stays
            (b"\x1b[9;130u", b"\x1b[9;2u"), // Shift-Tab, Num Lock
            (b"\x1b[1;5C", b"\x1b[1;5C"),   // Ctrl-Right as it was
            (b"\x1b[A", b"\x1b[A"),         // plain Up as it was
        ];
        for (input, want) in cases {
            assert_eq!(strip_locks(input.to_vec()), want, "{}", String::from_utf8_lossy(input));
        }
    }
}
