//! `getopts` (XCU 4 getopts).

use std::fmt::Display;

use crate::shell::{Shell, is_name, report};

/// What `getopts` does to `OPTARG`.
#[derive(Debug, PartialEq, Eq)]
enum Optarg {
    Keep,
    Set(Vec<u8>),
    Unset,
}

/// The result of one call: the value for the variable, the change of `OPTARG`, the message for
/// standard error, and the place of the next call.
#[derive(Debug, PartialEq, Eq)]
struct Step {
    value: u8,
    optarg: Optarg,
    message: Option<String>,
    word: usize,
    at: usize,
    end: bool,
}

/// Finds the option at the place (`word`, 1 for the first, and `at`, the byte in the word, 0 at
/// its start) in `words`, with the rules of `optstring`.
fn step(optstring: &[u8], words: &[Vec<u8>], word: usize, at: usize) -> Step {
    let silent = optstring.first() == Some(&b':');
    let letters = optstring.get(usize::from(silent)..).unwrap_or_default();
    let end =
        |to| Step { value: b'?', optarg: Optarg::Keep, message: None, word: to, at: 0, end: true };
    let Some(text) = words.get(word - 1) else {
        return end(word);
    };
    let at = if at < text.len() { at } else { 0 };
    if at == 0 {
        if text == b"--" {
            return end(word + 1);
        }
        if text.len() < 2 || text.first() != Some(&b'-') {
            return end(word);
        }
    }
    let pos = at.max(1);
    let letter = text.get(pos).copied().unwrap_or(0);
    let shown = char::from(letter);
    let mut next = Step {
        value: letter,
        optarg: Optarg::Set(Vec::new()),
        message: None,
        word,
        at: pos + 1,
        end: false,
    };
    match letters.iter().position(|&b| b == letter && b != b':') {
        None if silent => (next.value, next.optarg) = (b'?', Optarg::Set(vec![letter])),
        None => {
            next.value = b'?';
            next.optarg = Optarg::Unset;
            next.message = Some(format!("Illegal option -{shown}"));
        }
        Some(index) if letters.get(index + 1) == Some(&b':') => {
            let rest = text.get(pos + 1..).unwrap_or_default();
            next.at = text.len();
            if !rest.is_empty() {
                next.optarg = Optarg::Set(rest.to_vec());
            } else if let Some(arg) = words.get(word) {
                next.optarg = Optarg::Set(arg.clone());
                next.word += 1;
            } else if silent {
                (next.value, next.optarg) = (b':', Optarg::Set(vec![letter]));
            } else {
                next.value = b'?';
                next.optarg = Optarg::Unset;
                next.message = Some(format!("No arg for -{shown} option"));
            }
        }
        Some(_) => {}
    }
    if next.at >= text.len() {
        next.word += 1;
        next.at = 0;
    }
    next
}

fn fail(src: &str, offset: usize, message: impl Display) -> u8 {
    report(src, offset, message);
    2
}

/// `getopts optstring name [arg...]`: parses the next option of `arg`, or of the positional
/// parameters. Gives 1 at the end of the options.
pub(super) fn getopts(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let [optstring, name, given @ ..] = args else {
        return fail(src, offset, "getopts: Usage: getopts optstring var [arg...]");
    };
    if !is_name(name) {
        let name = String::from_utf8_lossy(name);
        return fail(src, offset, format_args!("getopts: {name}: bad variable name"));
    }
    let words = if given.is_empty() { &sh.positional } else { given };
    let (word, at) = sh.getopts;
    let next = step(optstring, words, word.max(1), at);
    if let Some(message) = &next.message {
        report(src, offset, message);
    }
    // `OPTIND` is the next word, also inside a group of letters.
    let optind = next.word + usize::from(next.at > 0);
    let assigned = sh.set_var(name, vec![next.value]).and_then(|()| {
        match next.optarg {
            Optarg::Keep => {}
            Optarg::Set(value) => sh.set_var(b"OPTARG", value)?,
            Optarg::Unset => sh.unset_var(b"OPTARG")?,
        }
        sh.set_var(b"OPTIND", optind.to_string().into_bytes())
    });
    if assigned.is_err() {
        let name = String::from_utf8_lossy(name);
        return fail(src, offset, format_args!("getopts: {name}: is read only"));
    }
    // Assigning `OPTIND` reset the place in the word: put it back.
    sh.getopts = (next.word, next.at);
    u8::from(next.end)
}

#[cfg(test)]
mod tests;
