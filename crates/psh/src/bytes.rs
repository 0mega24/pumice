//! Source bytes that are not UTF-8, as text for the parser. Each such byte
//! `b` becomes the one char `U+10FF00 + b`; a real char of that range is mapped byte by byte too,
//! so [`decode`] gives back every input of [`encode`] exactly. Also the visible form of the control
//! characters in a name.

use std::borrow::Cow;
use std::io::Write;
use std::os::fd::RawFd;

use crate::sys;

/// The char of byte 0; the bytes 0x80..=0xFF use `U+10FF80..=U+10FFFF`.
const BASE: u32 = 0x10_ff00;

/// The first byte of each char of the range; text without it has nothing to map.
const LEAD: u8 = 0xf4;

/// `src` as text, with each byte that is not UTF-8 (or is part of a char of the range) as its char.
pub(crate) fn encode(src: &[u8]) -> Cow<'_, str> {
    if !src.contains(&LEAD)
        && let Ok(text) = std::str::from_utf8(src)
    {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(src.len() * 2);
    for chunk in src.utf8_chunks() {
        for c in chunk.valid().chars() {
            if byte(c).is_some() {
                push_bytes(&mut out, c.encode_utf8(&mut [0; 4]).as_bytes());
            } else {
                out.push(c);
            }
        }
        push_bytes(&mut out, chunk.invalid());
    }
    Cow::Owned(out)
}

/// Appends the char of each byte of `bytes`; each one is 0x80 or more.
fn push_bytes(out: &mut String, bytes: &[u8]) {
    out.extend(bytes.iter().filter_map(|&b| char::from_u32(BASE + u32::from(b))));
}

/// The bytes of `text`, with each char of the range as its byte.
pub(crate) fn decode(text: &str) -> Cow<'_, [u8]> {
    if !text.as_bytes().contains(&LEAD) {
        return Cow::Borrowed(text.as_bytes());
    }
    let mut out = Vec::with_capacity(text.len());
    for c in text.chars() {
        match byte(c) {
            Some(b) => out.push(b),
            None => out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes()),
        }
    }
    Cow::Owned(out)
}

/// The byte that `c` stands for, when it is a char of the range.
pub(crate) fn byte(c: char) -> Option<u8> {
    u8::try_from(u32::from(c).checked_sub(BASE)?).ok().filter(|b| *b >= 0x80)
}

/// `text` with its control characters, but those of `keep`, as escapes, so that a name can not drive
/// the terminal. A byte that is a C1 control for a terminal with no UTF-8 is an escape too.
pub(crate) fn shown(text: &[u8], keep: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    // A write to a vector does not fail.
    for chunk in text.utf8_chunks() {
        for c in chunk.valid().chars() {
            drop(if c.is_control() && !keep.contains(c) {
                write!(out, "{}", c.escape_default())
            } else {
                write!(out, "{c}")
            });
        }
        for &b in chunk.invalid() {
            drop(if b < 0xa0 { write!(out, "\\x{b:02x}") } else { out.write_all(&[b]) });
        }
    }
    out
}

/// The lines `text` of a message for the descriptor `fd`: [`shown`] on a terminal, else as they are.
pub(crate) fn lines_for(fd: RawFd, text: &[u8]) -> Cow<'_, [u8]> {
    if sys::is_tty(fd) { Cow::Owned(shown(text, "\n\t")) } else { Cow::Borrowed(text) }
}

#[cfg(test)]
mod tests;
