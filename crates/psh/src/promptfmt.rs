//! The prompt escapes of zsh (`%n`, `%~`, `%B`, `%F{red}`) for `print -P`.

use crate::shell::Shell;
use crate::sys;

/// A colour name or number of `%F{..}` and `%K{..}` as the SGR parameter: `base` + 0-7 for the
/// eight colours, else a 256-colour index. `None` for a name that zsh has no colour for.
fn colour(name: &[u8], base: u8) -> Option<String> {
    const NAMES: [&[u8]; 8] =
        [b"black", b"red", b"green", b"yellow", b"blue", b"magenta", b"cyan", b"white"];
    let n = match NAMES.iter().position(|known| *known == name) {
        Some(n) => n,
        None => std::str::from_utf8(name).ok()?.parse().ok()?,
    };
    Some(if n < 8 { format!("{}", usize::from(base) + n) } else { format!("{};5;{n}", base + 8) })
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
    let pwd = sh.var(b"PWD").map(<[u8]>::to_vec).or_else(sys::cwd).unwrap_or_default();
    let tilde = tilde(sh.var(b"HOME").unwrap_or_default(), &pwd);
    let (user, root) = sys::user();
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(&byte) = text.get(at) {
        at += 1;
        let Some(&code) = text.get(at).filter(|_| byte == b'%') else {
            out.push(byte);
            continue;
        };
        at += 1;
        let sgr = |n: &str| format!("\x1b[{n}m").into_bytes();
        let piece = match code {
            b'%' => b"%".to_vec(),
            b'n' => user.clone().into_bytes(),
            b'M' => sys::host_name().into_bytes(),
            b'm' => sys::host_name().split('.').next().unwrap_or_default().as_bytes().to_vec(),
            b'~' => tilde.clone(),
            b'/' | b'd' => pwd.clone(),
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
                let rest = text.get(at..).unwrap_or_default();
                let named = rest
                    .strip_prefix(b"{")
                    .and_then(|r| r.iter().position(|&b| b == b'}').map(|n| r.split_at(n).0));
                let sequence =
                    named.and_then(|name| colour(name, if code == b'F' { 30 } else { 40 }));
                if let (Some(name), Some(sequence)) = (named, sequence) {
                    at += name.len() + 2;
                    sgr(&sequence)
                } else {
                    vec![b'%', code]
                }
            }
            _ => vec![b'%', code],
        };
        out.extend_from_slice(&piece);
    }
    out
}
