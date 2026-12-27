//! `fc` (XCU `fc`): lists the history, or runs commands of it again, after an edit or a change.

use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;

use super::write_out;
use crate::bytes::lines_for;
use crate::script;
use crate::shell::{Exec, Shell, report};

/// `fc [-r] [-e editor] [first [last]]`, `fc -l [-nr] [first [last]]`, `fc -s [old=new] [first]`.
pub(super) fn fc(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let (mut list, mut plain, mut reverse, mut again) = (false, false, false, false);
    let mut editor = None;
    let mut rest = args.iter().map(|arg| String::from_utf8_lossy(arg).into_owned()).peekable();
    // An argument like `-3` is a number, not an option.
    while let Some(arg) = rest
        .next_if(|a| a.starts_with('-') && a.chars().nth(1).is_some_and(|c| !c.is_ascii_digit()))
    {
        if arg == "--" {
            break;
        }
        for letter in arg.chars().skip(1) {
            match letter {
                'l' => list = true,
                'n' => plain = true,
                'r' => reverse = true,
                's' => again = true,
                'e' => editor = rest.next(),
                _ => {
                    report(src, offset, format_args!("fc: Illegal option -{letter}"));
                    return Ok(2);
                }
            }
        }
    }
    let mut operands: Vec<String> = rest.collect();
    let change = if again && operands.first().is_some_and(|a| a.contains('=')) {
        Some(operands.remove(0))
    } else {
        None
    };
    let newest = sh.history.cmds.len().saturating_sub(1);
    // A number is the place from the start, or from the end when it is negative; a word is the
    // newest command that starts with it.
    let find = |arg: Option<&String>, default: usize| -> Option<usize> {
        let Some(arg) = arg else { return Some(default) };
        match arg.parse::<i64>() {
            Ok(n) if n > 0 => Some(usize::try_from(n - 1).map_or(newest, |at| at.min(newest))),
            Ok(n) => Some(newest.saturating_sub(
                usize::try_from(n.unsigned_abs().saturating_sub(1)).unwrap_or(newest),
            )),
            Err(_) => sh.history.cmds.iter().rposition(|cmd| cmd.starts_with(arg.as_str())),
        }
    };
    let first_default = if list { newest.saturating_sub(15) } else { newest };
    let (Some(first), Some(end)) = (
        find(operands.first(), first_default),
        find(operands.get(1), if list { newest } else { first_default }),
    ) else {
        report(src, offset, "fc: no command found");
        return Ok(1);
    };
    let end = if again { first } else { end };
    let mut picked: Vec<usize> =
        if first <= end { (first..=end).collect() } else { (end..=first).rev().collect() };
    if reverse {
        picked.reverse();
    }
    let cmds: Vec<&str> =
        picked.iter().filter_map(|&at| sh.history.cmds.get(at).map(String::as_str)).collect();
    if cmds.is_empty() {
        report(src, offset, "fc: no command found");
        return Ok(1);
    }
    if list {
        let lines: Vec<String> = picked
            .iter()
            .zip(&cmds)
            .map(|(&at, cmd)| {
                format!("{}\t{cmd}\n", if plain { String::new() } else { (at + 1).to_string() })
            })
            .collect();
        return Ok(write_out(src, offset, "fc", lines.concat().as_bytes()));
    }
    let mut text = cmds.join("\n");
    if let Some((old, new)) = change.as_deref().and_then(|c| c.split_once('=')) {
        text = text.replacen(old, new, 1);
    } else if !again {
        text = match edit(sh, &text, editor) {
            Ok(edited) => edited,
            Err(message) => {
                report(src, offset, format_args!("fc: {message}"));
                return Ok(1);
            }
        };
    }
    // The command is shown before it runs, as bash and ksh do.
    drop(std::io::stderr().write_all(&lines_for(2, format!("{text}\n").as_bytes())));
    // The history keeps the command that runs, not the `fc` that asked for it.
    sh.history.pending = format!("{text}\n");
    script::run_text(sh, text)
}

/// Gives the text of `cmds` after the editor changed the file that holds it. The editor is
/// `-e`, else `FCEDIT`, else `ed`.
pub(crate) fn edit(sh: &mut Shell, cmds: &str, editor: Option<String>) -> Result<String, String> {
    let editor = editor
        .or_else(|| sh.var(b"FCEDIT").map(|v| String::from_utf8_lossy(v).into_owned()))
        .unwrap_or_else(|| "ed".to_owned());
    let path = std::env::temp_dir().join(format!("psh-fc-{}", sh.pid));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .map_err(|err| format!("{}: {err}", path.display()))?;
    // The history does not take the command being read for the editor.
    let pending = std::mem::take(&mut sh.history.pending);
    let written = writeln!(file, "{cmds}");
    // The editor is a command of the shell, so that `-e 'sed -i s/a/b/'` and functions work.
    let ran = written.map_err(|err| err.to_string()).and_then(|()| {
        match script::run_text(
            sh,
            format!("{editor} '{}'", path.display().to_string().replace('\'', "'\\''")),
        ) {
            Ok(0) => Ok(()),
            _ => Err("the editor failed".to_owned()),
        }
    });
    sh.history.pending = pending;
    let text = crate::sys::may_fail(|| std::fs::read_to_string(&path))
        .map(|text| text.trim_end().to_owned())
        .map_err(|err| err.to_string());
    drop(std::fs::remove_file(&path));
    ran.and(text)
}
