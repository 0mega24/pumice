//! The menu of completions below the line.

use std::ops::Range;

use unicode_width::UnicodeWidthChar;

use crate::screen::{RESET, char_width};

/// Bold and underline, and their end: the part of a match that the user typed. The end leaves the
/// other styles of the cell.
const TYPED: &str = "\x1b[1;4m";
const TYPED_END: &str = "\x1b[22;24m";

/// A match: the word, its description and the text to show instead of the word.
type Entry = (String, String, Option<String>);

/// The matches of a word of the line.
#[derive(Debug)]
pub(crate) struct Menu {
    /// The bytes of the word in the line.
    pub(crate) place: Range<usize>,

    /// The word as typed: the part of each match that the menu marks.
    pub(crate) typed: String,

    /// The words, each with its description, which can be empty, and the text to show instead of the
    /// word: the forms of a flag, two spaces apart.
    pub(crate) found: Vec<Entry>,

    /// The place in `found` of the chosen match.
    pub(crate) chosen: Option<usize>,

    /// Ctrl-S: the filter typed so far and all the matches, of which `found` keeps those that hold it.
    pub(crate) search: Option<(String, Vec<Entry>)>,
}

impl Menu {
    /// Shows the chosen match in the line in place of the word, the cursor at its end.
    pub(crate) fn put(&mut self, line: &mut String, cursor: &mut usize) {
        let Some((word, ..)) = self.chosen.and_then(|at| self.found.get(at)) else {
            return self.restore(line, cursor);
        };
        line.replace_range(self.place.clone(), word);
        self.place.end = self.place.start + word.len();
        *cursor = self.place.end;
    }

    /// Puts the typed word back in the line.
    pub(crate) fn restore(&mut self, line: &mut String, cursor: &mut usize) {
        line.replace_range(self.place.clone(), &self.typed);
        self.place.end = self.place.start + self.typed.len();
        *cursor = self.place.end;
    }

    /// Changes the filter of the search with `edit`, and chooses the first match that holds it.
    pub(crate) fn filter(&mut self, edit: impl FnOnce(&mut String)) {
        let Some((text, all)) = &mut self.search else { return };
        edit(text);
        let needle = text.to_lowercase();
        let holds = |(word, ..): &&Entry| word.to_lowercase().contains(&needle);
        self.found = all.iter().filter(holds).cloned().collect();
        self.chosen = (!self.found.is_empty()).then_some(0);
    }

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

    /// Chooses the match one column to the right, or to the left; at an end, none moves. The list
    /// runs down the columns, so a column is `height` matches of a menu `width` columns wide.
    pub(crate) fn sideways(&mut self, forward: bool, width: usize) {
        let Some(at) = self.chosen else { return self.step(forward) };
        let height = self.layout(width.saturating_sub(1)).2;
        let to = if forward { at + height } else { at.wrapping_sub(height) };
        if to < self.found.len() {
            self.chosen = Some(to);
        }
    }

    /// The columns of a word, of a cell, and the rows of the list, in `width` columns.
    fn layout(&self, width: usize) -> (usize, usize, usize) {
        let (mut word_cols, mut desc_cols) = (0, 0);
        for (word, desc, shown) in &self.found {
            word_cols = word_cols.max(text_width(shown.as_ref().unwrap_or(word)));
            // The parentheses.
            desc_cols = desc_cols.max(if desc.is_empty() { 0 } else { text_width(desc) + 2 });
        }
        // A very long name would leave no room for the descriptions.
        let word_cols = word_cols.min(width / 2).max(1);
        let cell = word_cols + if desc_cols > 0 { 2 + desc_cols } else { 0 };
        let cell = cell.clamp(1, width);
        (word_cols, cell, self.found.len().div_ceil((width + 2) / (cell + 2)).max(1))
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
        let mut rows = Vec::new();
        let mut height = height;
        if let Some((text, _)) = &self.search {
            let mut row = String::from(describe);
            let _ = push_fit(&mut row, &format!("search: {text}"), width);
            row.push_str(RESET);
            rows.push(row);
            height -= 1;
        }
        let (word_cols, cell, count) = self.layout(width);
        let page = if count > height { height - 1 } else { count };
        let chosen_row = self.chosen.unwrap_or(0) % count;
        let top = chosen_row - chosen_row % page;
        let end = count.min(top + page);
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
                let mut cut = String::new();
                let text = if text_width(text) > word_cols {
                    let _ = push_fit(&mut cut, text, word_cols - 1);
                    cut.push('…');
                    &cut
                } else {
                    text
                };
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A name of 140 columns is cut at half the width, so the descriptions of the others show.
    #[test]
    fn a_long_name_is_cut_and_the_descriptions_show() {
        let long = "x".repeat(140);
        let found = vec![
            (long, String::new(), None),
            ("ab".into(), "First".into(), None),
            ("cd".into(), "Second".into(), None),
        ];
        let menu = Menu { place: 0..0, typed: String::new(), found, chosen: None, search: None };
        let text = menu.rows(80, 10, ("", "")).join("\n");
        assert!(text.contains(&format!("{}…", "x".repeat(38))), "{text}");
        assert!(text.contains("(First)") && text.contains("(Second)"), "{text}");
    }

    /// Seven words of one column each fill three rows of a menu of 12 columns: the list runs down.
    #[test]
    fn sideways_moves_one_column_and_stops_at_the_ends() {
        let found = (0..7).map(|n| (format!("w{n}"), String::new(), None)).collect();
        let mut menu =
            Menu { place: 0..0, typed: String::new(), found, chosen: None, search: None };
        let mut at = |forward| {
            menu.sideways(forward, 12);
            menu.chosen
        };
        // Nothing chosen: as Tab and Shift-Tab.
        assert_eq!(at(true), Some(0));
        assert_eq!(at(true), Some(3));
        assert_eq!(at(true), Some(6));
        assert_eq!(at(true), Some(6));
        assert_eq!(at(false), Some(3));
        assert_eq!(at(false), Some(0));
        assert_eq!(at(false), Some(0));
    }
}
