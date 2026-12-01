//! The menu of completions below the line.

use std::ops::Range;

use unicode_width::UnicodeWidthChar;

use crate::screen::{RESET, char_width};

/// Bold and underline, and their end: the part of a match that the user typed. The end leaves the
/// other styles of the cell.
const TYPED: &str = "\x1b[1;4m";
const TYPED_END: &str = "\x1b[22;24m";

/// The matches of a word of the line.
#[derive(Debug)]
pub(crate) struct Menu {
    /// The bytes of the word in the line.
    pub(crate) place: Range<usize>,

    /// The word as typed: the part of each match that the menu marks.
    pub(crate) typed: String,

    /// The words, each with its description, which can be empty, and the text to show instead of the
    /// word: the forms of a flag, two spaces apart.
    pub(crate) found: Vec<(String, String, Option<String>)>,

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
    /// `colors` are the styles of a description and of the chosen match.
    pub(crate) fn rows(&self, width: usize, height: usize, colors: (&str, &str)) -> Vec<String> {
        let (describe, choose) = colors;
        // Text in the last column would wrap.
        let width = width.saturating_sub(1);
        if width == 0 || height < 2 {
            return Vec::new();
        }
        let (mut word_cols, mut desc_cols) = (0, 0);
        for (word, desc, shown) in &self.found {
            word_cols = word_cols.max(text_width(shown.as_ref().unwrap_or(word)));
            // The parentheses.
            desc_cols = desc_cols.max(if desc.is_empty() { 0 } else { text_width(desc) + 2 });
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
            for (column, (at, (word, desc, shown))) in cells.enumerate() {
                let start = column * (cell + 2);
                row.extend(std::iter::repeat_n(' ', start - used));
                let chosen = self.chosen == Some(at);
                row.push_str(if chosen { choose } else { "" });
                let split = shown.is_some();
                let text = shown.as_ref().unwrap_or(word);
                used = start + push_typed(&mut row, text, &self.typed, (split, cell));
                let room = cell.saturating_sub(word_cols + 2);
                if room > 0 && !desc.is_empty() {
                    row.extend(std::iter::repeat_n(' ', start + word_cols + 2 - used));
                    row.push_str(if chosen { "" } else { describe });
                    // A cut description loses its closing parenthesis.
                    used = start + word_cols + 2 + push_fit(&mut row, &format!("({desc})"), room);
                    row.push_str(if chosen { "" } else { RESET });
                }
                row.push_str(if chosen { RESET } else { "" });
            }
            rows.push(row);
        }
        if page < count {
            let mut row = String::from(describe);
            let _ = push_fit(&mut row, &format!("rows {}-{end} of {count}", top + 1), width);
            row.push_str(RESET);
            rows.push(row);
        }
        rows
    }
}

/// The columns of `text`; a control character has none and is not shown.
#[must_use]
pub fn text_width(text: &str) -> usize {
    text.chars().map(char_width).sum()
}

/// Appends what fits of `text` in `width` columns, with the start of each form that is `typed` marked.
/// `split`: the forms of a flag are the parts that two spaces part. Gives the columns that it takes.
fn push_typed(row: &mut String, text: &str, typed: &str, (split, width): (bool, usize)) -> usize {
    let mut used = 0;
    let forms = if split { text.split("  ").collect() } else { vec![text] };
    for (at, form) in forms.into_iter().enumerate() {
        if at > 0 {
            used += push_fit(row, "  ", width - used);
        }
        let (head, tail) = form.split_at(if form.starts_with(typed) { typed.len() } else { 0 });
        if !head.is_empty() {
            row.push_str(TYPED);
            used += push_fit(row, head, width - used);
            row.push_str(TYPED_END);
        }
        used += push_fit(row, tail, width - used);
    }
    used
}

/// Appends what fits of `text` in `width` columns. Gives the columns that it takes.
pub fn push_fit(row: &mut String, text: &str, width: usize) -> usize {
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
