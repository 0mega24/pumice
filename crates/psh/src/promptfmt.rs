//! The prompt escapes of zsh (`%n`, `%~`, `%B`, `%F{red}`) for `print -P`, `PS1` and `PS2`.

use crate::bytes::shown;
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

/// `text` with its `%` escapes made. An unknown escape stays as typed. The control characters of a
/// folder, user or host name are visible.
pub(crate) fn expand(sh: &Shell, text: &[u8]) -> Vec<u8> {
    let tilde = shown(&tilde(sh.var(b"HOME").unwrap_or_default(), &sh.cwd), "");
    let mut out = Vec::new();
    let mut at = 0;
    // The parameter of each attribute that is on: bold, standout, underline, the foreground and
    // the background, the order in which zsh writes them again.
    let mut on: [Option<String>; 5] = Default::default();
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
        // Writes `parameter` for the attribute `slot`, which `stays` on or not. As in zsh, `%B`,
        // `%b`, `%u` and `%s` then write the others again: `%b` turns all of them off.
        let mut sgr = |slot: usize, parameter: &str, stays: bool| {
            if let Some(attribute) = on.get_mut(slot) {
                *attribute = stays.then(|| parameter.to_owned());
            }
            let others = on.iter().enumerate().filter(|&(other, _)| other != slot);
            let again = others.filter_map(|(_, kept)| kept.as_deref());
            let all = std::iter::once(parameter).chain(again.filter(|_| b"Bbus".contains(&code)));
            all.flat_map(|n| format!("\x1b[{n}m").into_bytes()).collect::<Vec<u8>>()
        };
        let piece = match code {
            // Only the colour escapes take a number.
            _ if number.is_some() && !b"FKfk".contains(&code) => typed(),
            b'%' => b"%".to_vec(),
            // Looked up here only: a prompt with no `%n` or `%#` reads no user database.
            b'n' => shown(sys::user().0.as_bytes(), ""),
            b'M' => shown(sys::host_name().as_bytes(), ""),
            b'm' => shown(sys::host_name().split('.').next().unwrap_or_default().as_bytes(), ""),
            b'~' => tilde.clone(),
            b'/' | b'd' => shown(&sh.cwd, ""),
            // A path with one part keeps its leading `/`, as in zsh.
            b'c' if tilde.starts_with(b"/")
                && tilde.iter().copied().filter(|&b| b == b'/').count() == 1 =>
            {
                tilde.clone()
            }
            b'c' => tilde.rsplit(|&b| b == b'/').next().unwrap_or_default().to_vec(),
            b'#' => {
                if sys::user().1 {
                    b"#".to_vec()
                } else {
                    b"%".to_vec()
                }
            }
            b'?' => sh.status.to_string().into_bytes(),
            b'B' => sgr(0, "1", true),
            b'b' => sgr(0, "0", false),
            b'S' => sgr(1, "7", true),
            b's' => sgr(1, "27", false),
            b'U' => sgr(2, "4", true),
            b'u' => sgr(2, "24", false),
            b'f' => sgr(3, "39", false),
            b'k' => sgr(4, "49", false),
            b'F' | b'K' => {
                let (slot, base) = if code == b'F' { (3, 30) } else { (4, 40) };
                match text.get(at..).and_then(|rest| rest.strip_prefix(b"{")) {
                    // shortcut: no `#rrggbb`, when a prompt needs true colour.
                    Some(spec) if spec.starts_with(b"#") => typed(),
                    Some(spec) => {
                        let (n, length) = colour_number(spec);
                        let close = spec.iter().position(|&b| b == b'}');
                        at += 1 + close.map_or(length, |end| end + 1);
                        sgr(slot, &colour(n, base), u8::try_from(n).is_ok())
                    }
                    None => match number.unwrap_or(0) {
                        // zsh writes nothing, and the colour is then off for `%B` and its like.
                        ..0 => {
                            sgr(slot, "", false);
                            Vec::new()
                        }
                        n => sgr(slot, &colour(n, base), u8::try_from(n).is_ok()),
                    },
                }
            }
            _ => typed(),
        };
        out.extend_from_slice(&piece);
    }
    out
}
