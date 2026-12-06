//! The named actions of the editor, the key table that binds them, and the actions that change
//! only the buffer. A keymap is a table from the bytes of a key to an action, so that vi (I4b) and
//! Lua (M3) bind the same actions. The names are the readline names, in `CamelCase`.

use crate::screen::char_width;

/// Makes `Action` and `Action::named`, which finds an action by its name.
macro_rules! actions {
    ($($name:ident),* $(,)?) => {
        /// What a key does.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Action {
            $($name),*
        }

        impl Action {
            /// The action with this name, as written in the enum. The `Vi` actions have no name: they
            /// work through the state of vi mode, which a key bound by the user does not have.
            #[must_use]
            pub fn named(name: &str) -> Option<Self> {
                match name {
                    _ if name.starts_with("Vi") => None,
                    $(stringify!($name) => Some(Self::$name),)*
                    _ => None,
                }
            }
        }
    };
}

actions! {
    AcceptLine,
    Interrupt,
    EndOfFile,
    ReverseSearch,
    Complete,
    ClearScreen,
    UpLineOrHistory,
    DownLineOrHistory,
    BackwardChar,
    ForwardChar,
    BackwardWord,
    ForwardWord,
    BeginningOfLine,
    EndOfLine,
    DeleteChar,
    BackwardDeleteChar,
    KillLine,
    UnixLineDiscard,
    UnixWordRubout,
    KillWord,
    BackwardKillWord,
    Yank,
    TransposeChars,
    ViNextWord,
    ViPrevWord,
    ViEndWord,
    ViFirstNonBlank,
    ViInsertionMode,
    ViAppendMode,
    ViAppendEol,
    ViInsertBeg,
    ViDelete,
    ViChange,
    ViChangeEol,
    ViYank,
    ViPut,
    ViPutBefore,
    ViUndo,
    ViSearch,
    ViSearchAgain,
    ViRevSearchAgain,
    ViChangeChar,
    ViChangeCase,
    ViRedo,
    ViEditCommand,
}

use Action::{
    AcceptLine, BackwardChar, BackwardDeleteChar, BackwardKillWord, BackwardWord, BeginningOfLine,
    ClearScreen, DeleteChar, DownLineOrHistory, EndOfFile, EndOfLine, ForwardChar, ForwardWord,
    Interrupt, KillLine, KillWord, ReverseSearch, TransposeChars, UnixLineDiscard, UnixWordRubout,
    UpLineOrHistory, Yank,
};

/// The emacs keymap: the bytes of a key, as the terminal sends them, and its action.
const EMACS: &[(&[u8], Action)] = &[
    (b"\r", AcceptLine),
    (b"\n", AcceptLine),
    (b"\x03", Interrupt),
    (b"\x04", EndOfFile),
    (b"\x12", ReverseSearch),
    (b"\t", Action::Complete),
    (b"\x0c", ClearScreen),
    (b"\x10", UpLineOrHistory),
    (b"\x1b[A", UpLineOrHistory),
    (b"\x1bOA", UpLineOrHistory),
    (b"\x0e", DownLineOrHistory),
    (b"\x1b[B", DownLineOrHistory),
    (b"\x1bOB", DownLineOrHistory),
    (b"\x02", BackwardChar),
    (b"\x1b[D", BackwardChar),
    (b"\x1bOD", BackwardChar),
    (b"\x06", ForwardChar),
    (b"\x1b[C", ForwardChar),
    (b"\x1bOC", ForwardChar),
    (b"\x1bb", BackwardWord),
    (b"\x1b[1;5D", BackwardWord),
    (b"\x1bOd", BackwardWord), // rxvt
    (b"\x1bf", ForwardWord),
    (b"\x1b[1;5C", ForwardWord),
    (b"\x1bOc", ForwardWord), // rxvt
    (b"\x01", BeginningOfLine),
    (b"\x1b[H", BeginningOfLine),
    (b"\x1bOH", BeginningOfLine),
    (b"\x1b[1~", BeginningOfLine),
    (b"\x1b[7~", BeginningOfLine),
    (b"\x05", EndOfLine),
    (b"\x1b[F", EndOfLine),
    (b"\x1bOF", EndOfLine),
    (b"\x1b[4~", EndOfLine),
    (b"\x1b[8~", EndOfLine),
    (b"\x1b[3~", DeleteChar),
    (b"\x08", BackwardDeleteChar),
    (b"\x7f", BackwardDeleteChar),
    (b"\x0b", KillLine),
    (b"\x15", UnixLineDiscard),
    (b"\x17", UnixWordRubout),
    (b"\x1bd", KillWord),
    (b"\x1b\x7f", BackwardKillWord),
    (b"\x19", Yank),
    (b"\x14", TransposeChars),
];

/// The action of the key with these bytes, `None` when it is not bound.
pub(crate) fn lookup(key: &[u8]) -> Option<Action> {
    EMACS.iter().find(|&&(bytes, _)| bytes == key).map(|&(_, action)| action)
}

/// Does `action` of a key that changes only the buffer: `line`, the byte `cursor` in it and the
/// `kill` text that Yank puts back. Any other action does nothing here.
pub(crate) fn apply(action: Action, line: &mut String, cursor: &mut usize, kill: &mut String) {
    let here = *cursor;
    let alnum = char::is_alphanumeric;
    match action {
        BackwardChar => *cursor = before(line, here),
        ForwardChar => *cursor = after(line, here),
        BackwardWord => *cursor = word_start(line, here, alnum),
        ForwardWord => *cursor = word_end(line, here, alnum),
        BeginningOfLine => *cursor = line_start(line, here),
        EndOfLine => *cursor = line_end(line, here),
        KillLine => cut(line, cursor, kill, here, line_end(line, here)),
        DeleteChar | EndOfFile => delete(line, here),
        BackwardDeleteChar if here > 0 => {
            *cursor = before(line, here);
            delete(line, *cursor);
        }
        UnixLineDiscard => cut(line, cursor, kill, line_start(line, here), here),
        UnixWordRubout => cut(line, cursor, kill, word_start(line, here, not_space), here),
        KillWord => cut(line, cursor, kill, here, word_end(line, here, alnum)),
        BackwardKillWord => cut(line, cursor, kill, word_start(line, here, alnum), here),
        Yank => {
            line.insert_str(here, kill);
            *cursor += kill.len();
        }
        TransposeChars => transpose(line, cursor),
        BackwardDeleteChar
        | AcceptLine
        | Interrupt
        | ReverseSearch
        | Action::Complete
        | ClearScreen
        | UpLineOrHistory
        | DownLineOrHistory
        | Action::ViNextWord
        | Action::ViPrevWord
        | Action::ViEndWord
        | Action::ViFirstNonBlank
        | Action::ViInsertionMode
        | Action::ViAppendMode
        | Action::ViAppendEol
        | Action::ViInsertBeg
        | Action::ViDelete
        | Action::ViChange
        | Action::ViChangeEol
        | Action::ViYank
        | Action::ViPut
        | Action::ViPutBefore
        | Action::ViUndo
        | Action::ViSearch
        | Action::ViSearchAgain
        | Action::ViRevSearchAgain
        | Action::ViChangeChar
        | Action::ViChangeCase
        | Action::ViRedo
        | Action::ViEditCommand => {}
    }
}

/// The byte index in the line above (`up`) or below the cursor, in the same column; `None` when the
/// buffer has no such line.
pub(crate) fn vertical(line: &str, cursor: usize, up: bool) -> Option<usize> {
    let start = line_start(line, cursor);
    let column: usize = line.get(start..cursor)?.chars().map(char_width).sum();
    let target = if up {
        line_start(line, start.checked_sub(1)?)
    } else {
        let end = line_end(line, cursor);
        (end < line.len()).then_some(end + 1)?
    };
    let (mut at, mut used) = (target, 0);
    for c in line.get(target..)?.chars().take_while(|&c| c != '\n') {
        if used >= column {
            break;
        }
        used += char_width(c);
        at += c.len_utf8();
    }
    Some(at)
}

/// The byte index of the character before `cursor`.
pub(crate) fn before(line: &str, cursor: usize) -> usize {
    line.get(..cursor).and_then(|head| head.char_indices().next_back()).map_or(0, |(at, _)| at)
}

/// The byte index after the character at `cursor`.
pub(crate) fn after(line: &str, cursor: usize) -> usize {
    cursor + line.get(cursor..).and_then(|tail| tail.chars().next()).map_or(0, char::len_utf8)
}

/// The start of the line of the buffer that holds `cursor`.
pub(crate) fn line_start(line: &str, cursor: usize) -> usize {
    line.get(..cursor).and_then(|head| head.rfind('\n')).map_or(0, |at| at + 1)
}

/// The end (before the newline) of the line of the buffer that holds `cursor`.
pub(crate) fn line_end(line: &str, cursor: usize) -> usize {
    line.get(cursor..).map_or(cursor, |tail| cursor + tail.find('\n').unwrap_or(tail.len()))
}

/// The end of the next word after `cursor`; a word is a run of characters for which `in_word` is true.
pub(crate) fn word_end(line: &str, cursor: usize, in_word: fn(char) -> bool) -> usize {
    let tail = line.get(cursor..).unwrap_or_default();
    line.len() - tail.trim_start_matches(|c| !in_word(c)).trim_start_matches(in_word).len()
}

/// The start of the word before `cursor`.
fn word_start(line: &str, cursor: usize, in_word: fn(char) -> bool) -> usize {
    let head = line.get(..cursor).unwrap_or_default();
    head.trim_end_matches(|c| !in_word(c)).trim_end_matches(in_word).len()
}

/// The word of Ctrl-W is a run of characters that are not white space.
fn not_space(c: char) -> bool {
    !c.is_whitespace()
}

/// Deletes the character at `cursor`.
fn delete(line: &mut String, cursor: usize) {
    line.replace_range(cursor..after(line, cursor), "");
}

/// Moves `from..to` of the line to the kill text, and puts the cursor at `from`.
pub(crate) fn cut(
    line: &mut String,
    cursor: &mut usize,
    kill: &mut String,
    from: usize,
    to: usize,
) {
    if from < to {
        *kill = line.drain(from..to).collect();
    }
    *cursor = from;
}

/// Swaps the character before the cursor with the one at it; at the end of the line, the last two.
fn transpose(line: &mut String, cursor: &mut usize) {
    let pivot = if *cursor == line.len() { before(line, *cursor) } else { *cursor };
    let first = before(line, pivot);
    if first == pivot {
        return;
    }
    let end = after(line, pivot);
    let swapped: String = line.get(pivot..end).into_iter().chain(line.get(first..pivot)).collect();
    line.replace_range(first..end, &swapped);
    *cursor = end;
}
