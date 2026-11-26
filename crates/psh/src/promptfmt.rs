//! The prompt escapes of zsh (`%n`, `%~`, `%B`, `%F{red}`) for `print -P`.

use crate::shell::Shell;
use crate::sys;

/// The SGR parameter of colour `n` for the foreground (`base` 30) or the background (40), as zsh
/// writes it on a 256-colour terminal. A number that is no colour gives the default colour.
fn colour(n: i64, base: u8) -> String {
    match u8::try_from(n) {
        Ok(n @ 0..=7) => (base + n).to_string(),
        Ok(n @ 8..=15) => (base + 52 + n).to_string(),
        Ok(n) => format!("{};5;{n}", base + 8),
        Err(_) => (base + 9).to_string(),
    }
}

/// The colour number at the start of `spec` (the text after `{`) and the length that gives it. A
/// word is a colour name or the start of one; other text is a decimal number, 0 without a digit.
/// -1 is no colour (`default`, an unknown word).
fn colour_number(spec: &[u8]) -> (i64, usize) {
    const NAMES: [&[u8]; 8] =
        [b"black", b"red", b"green", b"yellow", b"blue", b"magenta", b"cyan", b"white"];
    let letters = spec.iter().take_while(|b| b.is_ascii_alphabetic()).count();
    if let Some(word) = spec.get(..letters).filter(|word| !word.is_empty()) {
        let found = NAMES.iter().zip(0..).find(|(name, _)| name.starts_with(word));
        return (found.map_or(-1, |(_, n)| n), letters);
    }
    let number = spec.trim_ascii_start();
    let sign = usize::from(matches!(number.first(), Some(b'+' | b'-')));
    let digits = number.iter().skip(sign).take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 {
        return (0, 0);
    }
    let end = spec.len() - number.len() + sign + digits;
    let text = number.get(..sign + digits).and_then(|text| std::str::from_utf8(text).ok());
    (text.and_then(|text| text.parse().ok()).unwrap_or(-1), end)
}

/// `path` with a leading `home` folder written as `~` (`%~`, `dirs`).
pub(crate) fn tilde(home: &[u8], path: &[u8]) -> Vec<u8> {
    match path.strip_prefix(home) {
        Some(rest) if home.len() > 1 && (rest.is_empty() || rest.starts_with(b"/")) => {
            [b"~", rest].concat()
        }
        _ => path.to_vec(),
    }
}

/// `text` with its `%` escapes made. An unknown escape stays as typed.
pub(crate) fn expand(sh: &Shell, text: &[u8]) -> Vec<u8> {
    let tilde = tilde(sh.var(b"HOME").unwrap_or_default(), &sh.cwd);
    let (user, root) = sys::user();
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(&byte) = text.get(at) {
        at += 1;
        if byte != b'%' {
            out.push(byte);
            continue;
        }
        // The number before the letter (`%1F`); a lone `-` is -1.
        let start = at - 1;
        let minus = text.get(at) == Some(&b'-');
        at += usize::from(minus);
        let digits = text.iter().skip(at).map_while(|b| char::from(*b).to_digit(10));
        let (value, count) = digits.fold((0_i64, 0), |(value, count), d| {
            (value.saturating_mul(10).saturating_add(d.into()), count + 1)
        });
        at += count;
        let number = match (minus, count) {
            (false, 0) => None,
            (true, 0) => Some(-1),
            (true, _) => Some(-value),
            (false, _) => Some(value),
        };
        let Some(&code) = text.get(at) else {
            out.extend(text.iter().skip(start));
            break;
        };
        at += 1;
        let typed = || text.get(start..at).unwrap_or_default().to_vec();
        let sgr = |n: &str| format!("\x1b[{n}m").into_bytes();
        let piece = match code {
            // Only the colour escapes take a number.
            _ if number.is_some() && !b"FKfk".contains(&code) => typed(),
            b'%' => b"%".to_vec(),
            b'n' => user.clone().into_bytes(),
            b'M' => sys::host_name().into_bytes(),
            b'm' => sys::host_name().split('.').next().unwrap_or_default().as_bytes().to_vec(),
            b'~' => tilde.clone(),
            b'/' | b'd' => sh.cwd.clone(),
            // A path with one part keeps its leading `/`, as in zsh.
            b'c' if tilde.starts_with(b"/")
                && tilde.iter().copied().filter(|&b| b == b'/').count() == 1 =>
            {
                tilde.clone()
            }
            b'c' => tilde.rsplit(|&b| b == b'/').next().unwrap_or_default().to_vec(),
            b'#' => {
                if root {
                    b"#".to_vec()
                } else {
                    b"%".to_vec()
                }
            }
            b'?' => sh.status.to_string().into_bytes(),
            b'B' => sgr("1"),
            b'b' => sgr("0"),
            b'U' => sgr("4"),
            b'u' => sgr("24"),
            b'S' => sgr("7"),
            b's' => sgr("27"),
            b'f' => sgr("39"),
            b'k' => sgr("49"),
            b'F' | b'K' => {
                let base = if code == b'F' { 30 } else { 40 };
                match text.get(at..).and_then(|rest| rest.strip_prefix(b"{")) {
                    // shortcut: no `#rrggbb`, when a prompt needs true colour.
                    Some(spec) if spec.starts_with(b"#") => typed(),
                    Some(spec) => {
                        let (n, length) = colour_number(spec);
                        let close = spec.iter().position(|&b| b == b'}');
                        at += 1 + close.map_or(length, |end| end + 1);
                        sgr(&colour(n, base))
                    }
                    None => match number.unwrap_or(0) {
                        ..0 => Vec::new(),
                        n => sgr(&colour(n, base)),
                    },
                }
            }
            _ => typed(),
        };
        out.extend_from_slice(&piece);
    }
    out
}
