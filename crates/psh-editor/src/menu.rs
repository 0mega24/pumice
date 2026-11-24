//! The menu of completions below the line.

use std::ops::Range;

use unicode_width::UnicodeWidthChar;

use crate::screen::{RESET, char_width};

/// The look of a description.
const DIM: &str = "\x1b[2m";

/// The look of the chosen match.
const CHOSEN: &str = "\x1b[7m";

/// The matches of a word of the line.
#[derive(Debug)]
pub(crate) struct Menu {
    /// The bytes of the word in the line.
    pub(crate) place: Range<usize>,

    /// The words, each with its description, which can be empty.
    pub(crate) found: Vec<(String, String)>,

    /// The place in `found` of the chosen match.
    pub(crate) chosen: Option<usize>,
}

impl Menu {
    /// Chooses the next match, or the one before; the ends of the list join.
    pub(crate) fn step(&mut self, forward: bool) {
        let last = self.found.len().saturating_sub(1);
        self.chosen = Some(match self.chosen {
            Some(at) if forward && at < last => at + 1,
            Some(at) if !forward && at > 0 => at - 1,
            Some(_) | None if forward => 0,
            Some(_) | None => last,
        });
    }

    /// The menu as rows of less than `width` columns, at most `height` of them: the list runs down
    /// the aligned columns. When it does not fit, the page with the chosen match, and its place.
    pub(crate) fn rows(&self, width: usize, height: usize) -> Vec<String> {
        // Text in the last column would wrap.
        let width = width.saturating_sub(1);
        if width == 0 || height < 2 {
            return Vec::new();
        }
        let (mut word_cols, mut desc_cols) = (0, 0);
        for (word, desc) in &self.found {
            word_cols = word_cols.max(text_width(word));
            desc_cols = desc_cols.max(text_width(desc));
        }
        let cell = word_cols + if desc_cols > 0 { 2 + desc_cols } else { 0 };
        let cell = cell.clamp(1, width);
        let count = self.found.len().div_ceil((width + 2) / (cell + 2)).max(1);
        let page = if count > height { height - 1 } else { count };
        let chosen_row = self.chosen.unwrap_or(0) % count;
        let top = chosen_row - chosen_row % page;
        let end = count.min(top + page);
        let mut rows = Vec::with_capacity(end - top + 1);
        for first in top..end {
            let (mut row, mut used) = (String::new(), 0);
            let cells = self.found.iter().enumerate().skip(first).step_by(count);
            for (column, (at, (word, desc))) in cells.enumerate() {
                let start = column * (cell + 2);
                row.extend(std::iter::repeat_n(' ', start - used));
                let chosen = self.chosen == Some(at);
                row.push_str(if chosen { CHOSEN } else { "" });
                used = start + push_fit(&mut row, word, cell);
                let room = cell.saturating_sub(word_cols + 2);
                if room > 0 && !desc.is_empty() {
                    row.extend(std::iter::repeat_n(' ', start + word_cols + 2 - used));
                    row.push_str(if chosen { "" } else { DIM });
                    used = start + word_cols + 2 + push_fit(&mut row, desc, room);
                    row.push_str(if chosen { "" } else { RESET });
                }
                row.push_str(if chosen { RESET } else { "" });
            }
            rows.push(row);
        }
        if page < count {
            let mut row = String::from(DIM);
            let _ = push_fit(&mut row, &format!("rows {}-{end} of {count}", top + 1), width);
            row.push_str(RESET);
            rows.push(row);
        }
        rows
    }
}

/// The columns of `text`; a control character has none and is not shown.
fn text_width(text: &str) -> usize {
    text.chars().map(char_width).sum()
}

/// Appends what fits of `text` in `width` columns. Gives the columns that it takes.
fn push_fit(row: &mut String, text: &str, width: usize) -> usize {
    let mut used = 0;
    for c in text.chars().filter(|c| c.width().is_some()) {
        if used + char_width(c) > width {
            break;
        }
        used += char_width(c);
        row.push(c);
    }
    used
}
