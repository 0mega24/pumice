//! Arithmetic expansion (XCU 2.6.4).

use crate::expand::expand_single;
use crate::shell::{Flow, Shell, report};

/// The value of `$((text))` as decimal text. `text` is expanded as in double quotes first, then
/// evaluated. An error is an expansion error: the shell exits with status 2 (XCU 2.8.1).
pub(crate) fn expand(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    text: &str,
) -> Result<Vec<u8>, Flow> {
    let word = psh_syntax::parse_arithmetic(text).or_else(|err| fail(src, offset, &err.message))?;
    // The spans of `word` are offsets into `text`.
    let expr = expand_single(sh, text, &word)?.into_bytes();
    match eval(sh, &expr) {
        Ok(value) => Ok(value.to_string().into_bytes()),
        Err(message) => {
            fail(src, offset, &format!("{message}: \"{}\"", String::from_utf8_lossy(&expr)))
        }
    }
}

fn fail<T>(src: &str, offset: usize, message: &str) -> Result<T, Flow> {
    report(src, offset, format_args!("arithmetic expression: {message}"));
    Err(Flow::Exit(2))
}

/// Evaluates the expression `expr`. Assignments in it change the variables of `sh`.
fn eval(sh: &mut Shell, expr: &[u8]) -> Result<i64, String> {
    let _ = (sh, expr);
    Err("not supported yet".to_owned())
}
