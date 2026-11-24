//! The vi keymap (XCU `sh`, "Command Line Editing (vi-mode)"). Insert mode takes the emacs keys;
//! command mode takes the keys of `COMMAND`, with a count and the operators d, c and y.

use crate::keymap::{Action, after, before, cut, line_end, line_start};

use Action::{
    BackwardChar, BackwardDeleteChar, BeginningOfLine, DeleteChar, DownLineOrHistory, EndOfLine,
    ForwardChar, KillLine, UpLineOrHistory, ViAppendEol, ViAppendMode, ViChange, ViChangeCase,
    ViChangeChar, ViChangeEol, ViDelete, ViEditCommand, ViEndWord, ViFirstNonBlank, ViInsertBeg,
    ViInsertionMode, ViNextWord, ViPrevWord, ViPut, ViPutBefore, ViRedo, ViRevSearchAgain,
    ViSearch, ViSearchAgain, ViUndo, ViYank,
};

/// The command mode keymap.
const COMMAND: &[(char, Action)] = &[
    ('h', BackwardChar),
    ('\x08', BackwardChar),
    ('\x7f', BackwardChar),
    ('l', ForwardChar),
    (' ', ForwardChar),
    ('w', ViNextWord),
    ('b', ViPrevWord),
    ('e', ViEndWord),
    ('0', BeginningOfLine),
    ('^', ViFirstNonBlank),
    ('$', EndOfLine),
    ('k', UpLineOrHistory),
    ('-', UpLineOrHistory),
    ('j', DownLineOrHistory),
    ('+', DownLineOrHistory),
    ('/', ViSearch),
    ('n', ViSearchAgain),
    ('N', ViRevSearchAgain),
    ('i', ViInsertionMode),
    ('a', ViAppendMode),
    ('A', ViAppendEol),
    ('I', ViInsertBeg),
    ('x', DeleteChar),
    ('X', BackwardDeleteChar),
    ('D', KillLine),
    ('C', ViChangeEol),
    ('d', ViDelete),
    ('c', ViChange),
    ('y', ViYank),
    ('p', ViPut),
    ('P', ViPutBefore),
    ('u', ViUndo),
    ('.', ViRedo),
    ('v', ViEditCommand),
    ('r', ViChangeChar),
    ('~', ViChangeCase),
];

/// The largest count: more repeats nothing useful, and a product of two counts stays in range.
const MAX_COUNT: usize = 9999;

/// A command that changed the line.
#[derive(Debug, Clone)]
struct Change {
    count: usize,

    /// The keys of the command, less the count.
    keys: String,

    /// The text typed in the insert mode that the command started.
    text: String,
}

/// The state of vi mode. A new line starts in insert mode.
#[derive(Debug, Default)]
pub(crate) struct Vi {
    /// True in command mode.
    command: bool,

    /// The digits typed before a command.
    count: Option<usize>,

    /// The operator that waits for its motion, or the `r` that waits for its character, and the
    /// count typed before it.
    operator: Option<(Action, usize)>,

    /// The line and cursor before the last change, which `u` swaps with the present ones.
    undo: (String, usize),

    /// The keys of the command being typed, less the count.
    keys: String,

    /// Where the insert mode that a command started began.
    insert: Option<usize>,

    /// The last change, also of an earlier line, which `.` repeats.
    last: Option<Change>,

    /// The text of the last search, also of an earlier line.
    pub(crate) query: String,
}

impl Vi {
    pub(crate) fn in_command_mode(&self) -> bool {
        self.command
    }

    /// The text that `v` edits: `line`, or the command of `history` with the number typed before
    /// it, if there is one. Shortcut: a number from `MAX_COUNT` up is not found.
    pub(crate) fn edited(&mut self, line: &mut String, history: &[String]) -> Option<String> {
        match self.count.take() {
            None => Some(std::mem::take(line)),
            Some(number) if number < MAX_COUNT => history.get(number - 1).cloned(),
            Some(_) => None,
        }
    }

    /// Starts a new line, which keeps only what the commands repeat.
    pub(crate) fn start(&mut self) {
        let query = std::mem::take(&mut self.query);
        *self = Self { last: self.last.take(), query, ..Self::default() };
    }

    /// ESC: command mode, with the cursor on the last character typed.
    pub(crate) fn escape(&mut self, line: &str, cursor: &mut usize) {
        (self.command, self.count, self.operator) = (true, None, None);
        if let (Some(start), Some(last)) = (self.insert.take(), &mut self.last) {
            line.get(start..*cursor).unwrap_or_default().clone_into(&mut last.text);
        }
        clamp(line, cursor);
    }

    /// Does the command `key` on the line. Gives the actions that the editor does itself: history,
    /// search and `v`.
    #[expect(clippy::wildcard_enum_match_arm, reason = "the other actions change the text")]
    pub(crate) fn command(
        &mut self,
        key: char,
        line: &mut String,
        cursor: &mut usize,
        kill: &mut String,
    ) -> Option<Action> {
        // A 0 after a digit is part of the count; alone it moves to the start of the line.
        let digit = key.to_digit(10).and_then(|d| usize::try_from(d).ok());
        // After `r` each key is text.
        let replace = matches!(self.operator, Some((ViChangeChar, _)));
        if let Some(digit) = digit.filter(|&d| !replace && (d > 0 || self.count.is_some())) {
            self.count = Some((self.count.unwrap_or(0) * 10 + digit).min(MAX_COUNT));
            return None;
        }
        let operator = self.operator.take();
        let given = self.count.take();
        let count = given.unwrap_or(1) * operator.map_or(1, |(_, first)| first);
        let count = count.min(MAX_COUNT);
        if operator.is_none() {
            self.keys.clear();
        }
        self.keys.push(key);
        let before_change = (line.clone(), *cursor);
        let action = if replace {
            ViChangeChar
        } else {
            COMMAND.iter().find(|&&(k, _)| k == key).map(|&(_, action)| action)?
        };
        match (operator, action) {
            (Some((ViChangeChar, _)), _) => replace_chars(key, count, line, cursor),
            (Some((operator, _)), _) => self.operate(operator, action, count, line, cursor, kill),
            (None, ViDelete | ViChange | ViYank | ViChangeChar) => {
                self.operator = Some((action, count));
            }
            (None, ViUndo) => {
                let (old, at) = std::mem::replace(&mut self.undo, before_change.clone());
                (*line, *cursor) = (old, at);
            }
            (None, ViEditCommand) => {
                self.count = given;
                return Some(action);
            }
            (None, ViRedo) => self.redo(given, line, cursor, kill),
            (
                None,
                UpLineOrHistory | DownLineOrHistory | ViSearch | ViSearchAgain | ViRevSearchAgain,
            ) => return Some(action),
            (None, _) => self.simple(action, count, line, cursor, kill),
        }
        if action != ViUndo && (*line != before_change.0 || !self.command) {
            self.undo = before_change;
            if action != ViRedo {
                self.insert = (!self.command).then_some(*cursor);
                self.last = Some(Change { count, keys: self.keys.clone(), text: String::new() });
            }
        }
        if self.command {
            clamp(line, cursor);
        }
        None
    }

    /// `.`: types the last change again, with its count or the `given` one.
    fn redo(
        &mut self,
        given: Option<usize>,
        line: &mut String,
        cursor: &mut usize,
        kill: &mut String,
    ) {
        let Some(last) = self.last.clone() else { return };
        self.count = Some(given.unwrap_or(last.count));
        for key in last.keys.chars() {
            let _ = self.command(key, line, cursor, kill);
        }
        if !self.command {
            line.insert_str(*cursor, &last.text);
            *cursor += last.text.len();
            self.escape(line, cursor);
        }
    }

    /// A command with no operator: a motion, an insert or a change of the text.
    #[expect(clippy::wildcard_enum_match_arm, reason = "the other actions are motions")]
    fn simple(
        &mut self,
        action: Action,
        count: usize,
        line: &mut String,
        cursor: &mut usize,
        kill: &mut String,
    ) {
        let here = *cursor;
        match action {
            ViInsertionMode => self.command = false,
            ViAppendMode => (self.command, *cursor) = (false, after(line, here)),
            ViAppendEol => (self.command, *cursor) = (false, line_end(line, here)),
            ViInsertBeg => (self.command, *cursor) = (false, line_start(line, here)),
            DeleteChar => {
                cut(line, cursor, kill, here, chars_end(count, line, here));
            }
            BackwardDeleteChar => {
                let start = repeat(count, here, |at| before(line, at).max(line_start(line, here)));
                cut(line, cursor, kill, start, here);
            }
            ViChangeCase => {
                let end = chars_end(count, line, here);
                let old = line.get(here..end).unwrap_or_default();
                let new: String = old.chars().map(toggle_case).collect();
                line.replace_range(here..end, &new);
                *cursor = here + new.len();
            }
            KillLine => cut(line, cursor, kill, here, line_end(line, here)),
            ViChangeEol => {
                cut(line, cursor, kill, here, line_end(line, here));
                self.command = false;
            }
            ViPut | ViPutBefore => {
                let at = if action == ViPut { after(line, here) } else { here };
                let text = kill.repeat(count);
                line.insert_str(at, &text);
                *cursor = before(line, at + text.len());
            }
            _ => {
                if let Some((to, _)) = motion(action, count, line, here) {
                    *cursor = to;
                }
            }
        }
    }

    /// `operator` with the `motion` key: the text from the cursor to where the motion goes. The
    /// operator twice (dd, cc, yy) takes the whole line.
    fn operate(
        &mut self,
        operator: Action,
        key: Action,
        count: usize,
        line: &mut String,
        cursor: &mut usize,
        kill: &mut String,
    ) {
        let here = *cursor;
        let (from, to) = if key == operator {
            (line_start(line, here), line_end(line, here))
        } else {
            // `cw` changes the last word to its end, not to the start of the next one.
            let reach = if operator == ViChange && key == ViNextWord {
                let last = repeat(count - 1, here, |at| next_word(line, at));
                let end = run_end(line, last);
                Some((if end > last { end } else { next_word(line, last) }, false))
            } else {
                motion(key, count, line, here)
            };
            let Some((to, inclusive)) = reach else { return };
            if to < here {
                (to, here)
            } else {
                (here, if inclusive { after(line, to) } else { to })
            }
        };
        if operator == ViYank {
            *kill = line.get(from..to).unwrap_or_default().to_owned();
            *cursor = from;
        } else {
            cut(line, cursor, kill, from, to);
            self.command = operator != ViChange;
        }
    }
}

/// `r`: changes `count` characters to `c`, with the cursor on the last one. A control key that is
/// not text ends the command.
fn replace_chars(c: char, count: usize, line: &mut String, cursor: &mut usize) {
    let end = chars_end(count, line, *cursor);
    let width = line.get(*cursor..end).map_or(0, |old| old.chars().count());
    if !c.is_control() && width > 0 {
        line.replace_range(*cursor..end, &c.to_string().repeat(width));
        *cursor += c.len_utf8() * (width - 1);
    }
}

/// The character in the other case.
fn toggle_case(c: char) -> String {
    if c.is_lowercase() { c.to_uppercase().collect() } else { c.to_lowercase().collect() }
}

/// The end of the `count` characters from `at`, at most the end of the line.
fn chars_end(count: usize, line: &str, at: usize) -> usize {
    repeat(count, at, |place| after(line, place).min(line_end(line, at)))
}

/// The place that `count` times the motion `action` goes to from `at`, and whether an operator takes
/// the character there too. `None` when `action` is not a motion.
#[expect(clippy::wildcard_enum_match_arm, reason = "the other actions are not motions")]
fn motion(action: Action, count: usize, line: &str, at: usize) -> Option<(usize, bool)> {
    let step: fn(&str, usize) -> usize = match action {
        BackwardChar => before,
        ForwardChar => after,
        ViNextWord => next_word,
        ViPrevWord => prev_word,
        ViEndWord => end_word,
        BeginningOfLine => return Some((line_start(line, at), false)),
        ViFirstNonBlank => return Some((first_non_blank(line, at), false)),
        EndOfLine => {
            return Some((before(line, line_end(line, at)).max(line_start(line, at)), true));
        }
        _ => return None,
    };
    Some((repeat(count, at, |place| step(line, place)), action == ViEndWord))
}

/// Applies `step` to `at` up to `count` times; stops when it stays in place, so a big count costs
/// one pass over the line.
fn repeat(count: usize, at: usize, step: impl Fn(usize) -> usize) -> usize {
    let mut place = at;
    for _ in 0..count {
        let next = step(place);
        if next == place {
            break;
        }
        place = next;
    }
    place
}

/// Moves the cursor off the end of the line: in command mode it sits on a character.
pub(crate) fn clamp(line: &str, cursor: &mut usize) {
    if *cursor > line_start(line, *cursor) && *cursor >= line_end(line, *cursor) {
        *cursor = before(line, *cursor);
    }
}

/// The class of a character: white space, a word character, or other.
fn class(c: char) -> u8 {
    if c.is_whitespace() { 0 } else { 1 + u8::from(!(c.is_alphanumeric() || c == '_')) }
}

/// The end of the run of characters of one class that starts at `at`; `at` itself on white space.
fn run_end(line: &str, at: usize) -> usize {
    let tail = line.get(at..).unwrap_or_default();
    let first = tail.chars().next().map_or(0, class);
    line.len() - tail.trim_start_matches(|c| first != 0 && class(c) == first).len()
}

/// The start of the next word.
fn next_word(line: &str, at: usize) -> usize {
    let rest = line.get(run_end(line, at)..).unwrap_or_default();
    line.len() - rest.trim_start().len()
}

/// The start of the word before `at`.
fn prev_word(line: &str, at: usize) -> usize {
    let head = line.get(..at).unwrap_or_default().trim_end();
    let last = head.chars().next_back().map_or(0, class);
    head.trim_end_matches(|c| class(c) == last).len()
}

/// The last character of the word after `at`.
fn end_word(line: &str, at: usize) -> usize {
    let tail = line.get(after(line, at)..).unwrap_or_default().trim_start();
    let first = tail.chars().next().map_or(0, class);
    before(line, line.len() - tail.trim_start_matches(|c| class(c) == first).len())
}

/// The first character on the line that is not white space.
fn first_non_blank(line: &str, at: usize) -> usize {
    let start = line_start(line, at);
    let tail = line.get(start..line_end(line, at)).unwrap_or_default();
    start + tail.len() - tail.trim_start().len()
}
