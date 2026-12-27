//! The hooks that bash and zsh run at the prompt: `PROMPT_COMMAND`, the functions `precmd`, `preexec` and
//! `chpwd`, and the arrays with the names of more functions.

use std::rc::Rc;
use std::time::Instant;

use crate::shell::{Exec, Flow, Shell};
use crate::{bytes, exec, script};

/// The variables that name code for the prompt. An interactive shell does not take them from its environment.
pub(crate) const VARS: [&[u8]; 4] =
    [b"PROMPT_COMMAND", b"precmd_functions", b"preexec_functions", b"chpwd_functions"];

/// Runs the hooks of `event` with `args`, at the prompt only: a script and a startup file have no number of a prompt.
/// `$?` stays. The error is an `exit`, or a Ctrl-C that drops the command line.
pub(crate) fn run(sh: &mut Shell, event: &str, args: &[Vec<u8>]) -> Result<(), Flow> {
    if sh.prompt.number == 0 || sh.options.restricted || sh.options.posix {
        return Ok(());
    }
    if event == "precmd" {
        for (index, text) in items(sh, "PROMPT_COMMAND").into_iter().enumerate() {
            let text = bytes::encode(&text).into_owned();
            let file = sh.file.replace("PROMPT_COMMAND".to_owned());
            let from = format!("item {}", index + 1);
            let ran = one(sh, "PROMPT_COMMAND", &from, |sh| script::run_text(sh, text));
            sh.file = file;
            if !ran? {
                return Ok(());
            }
        }
    }
    let mut names = vec![event.as_bytes().to_vec()];
    names.extend(items(sh, &format!("{event}_functions")));
    for name in names {
        let Some(function) = sh.functions.get(&name).map(Rc::clone) else { continue };
        let ran = one(sh, event, &String::from_utf8_lossy(&name), |sh| {
            let result = exec::call(sh, &function, args);
            exec::settle(sh, &function.src, 0, None, result)
        });
        if !ran? {
            // The prompt comes, and `run_loop` would run the hooks again after an error.
            return if event == "precmd" { Ok(()) } else { Err(Flow::Error(130)) };
        }
    }
    Ok(())
}

/// The items of the variable `name`.
fn items(sh: &Shell, name: &str) -> Vec<Vec<u8>> {
    let value = sh.vars.get(name.as_bytes()).and_then(|var| var.value.as_ref());
    value.map_or_else(Vec::new, |v| v.values().into_iter().map(<[u8]>::to_vec).collect())
}

/// Runs one hook. False when Ctrl-C ended it; each other error ends this hook only.
fn one(
    sh: &mut Shell,
    event: &str,
    from: &str,
    body: impl FnOnce(&mut Shell) -> Exec,
) -> Result<bool, Flow> {
    let (status, since) = (sh.status, Instant::now());
    let errexit = std::mem::replace(&mut sh.errexit_ignored, true);
    let result = body(sh);
    (sh.errexit_ignored, sh.status) = (errexit, status);
    sh.timings.borrow_mut().hook(event, from, since.elapsed());
    match result {
        Err(flow @ Flow::Exit(_)) => Err(flow),
        result => Ok(result != Err(Flow::Error(130))),
    }
}
