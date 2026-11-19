//! Built-in utilities (XCU 2.15).

mod vars;

use crate::exec::{exec_external, program};
use crate::shell::{Exec, Flow, Shell, report};
use vars::Attribute;

/// A built-in utility. All of these are special built-ins (XCU 2.15): the command search finds
/// them before `PATH`, and an error in one makes a non-interactive shell exit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Builtin {
    Break,
    Colon,
    Continue,
    Exec,
    Exit,
    Export,
    Readonly,
    Return,
    Set,
    Shift,
    Unset,
}

impl Builtin {
    pub(crate) fn find(name: &[u8]) -> Option<Self> {
        match name {
            b"break" => Some(Self::Break),
            b":" => Some(Self::Colon),
            b"continue" => Some(Self::Continue),
            b"exec" => Some(Self::Exec),
            b"exit" => Some(Self::Exit),
            b"export" => Some(Self::Export),
            b"readonly" => Some(Self::Readonly),
            b"return" => Some(Self::Return),
            b"set" => Some(Self::Set),
            b"shift" => Some(Self::Shift),
            b"unset" => Some(Self::Unset),
            _ => None,
        }
    }

    /// Runs the built-in with the arguments `argv`, the name first.
    pub(crate) fn run(self, sh: &mut Shell, src: &str, offset: usize, argv: &[Vec<u8>]) -> Exec {
        let operands = argv.get(1..).unwrap_or_default();
        match self {
            Self::Break => leave(sh, src, offset, "break", operands, Flow::Break),
            Self::Colon => Ok(0),
            Self::Continue => leave(sh, src, offset, "continue", operands, Flow::Continue),
            Self::Exec => exec(sh, src, offset, operands),
            Self::Exit => exit(sh, src, offset, operands),
            Self::Export => vars::declare(sh, src, offset, Attribute::Export, operands),
            Self::Readonly => vars::declare(sh, src, offset, Attribute::Readonly, operands),
            Self::Return => Err(status_operand(sh, src, offset, "return", operands)
                .map_or_else(|flow| flow, Flow::Return)),
            Self::Set => vars::set(sh, src, offset, operands),
            Self::Shift => vars::shift(sh, src, offset, operands),
            Self::Unset => vars::unset(sh, src, offset, operands),
        }
    }
}

/// `break [n]` and `continue [n]`: `flow` for `n` loops, cut to the loop depth. Outside a loop
/// nothing happens.
fn leave(
    sh: &Shell,
    src: &str,
    offset: usize,
    name: &str,
    args: &[Vec<u8>],
    flow: fn(u32) -> Flow,
) -> Exec {
    let count = match args.first().map(|arg| (arg, parse_level(arg))) {
        None => 1,
        Some((_, Some(count))) => count,
        Some((arg, None)) => {
            let arg = String::from_utf8_lossy(arg);
            report(src, offset, format_args!("{name}: Illegal number: {arg}"));
            return Err(Flow::Exit(2));
        }
    };
    if sh.loop_depth == 0 {
        return Ok(0);
    }
    Err(flow(count.min(sh.loop_depth)))
}

/// The value of a run of decimal digits that is 1 or more. A value too big for `u32` is the
/// maximum, as the depth cuts it anyway.
fn parse_level(arg: &[u8]) -> Option<u32> {
    if arg.is_empty() || !arg.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let value = arg
        .iter()
        .fold(0_u32, |acc, &b| acc.saturating_mul(10).saturating_add(u32::from(b - b'0')));
    (value > 0).then_some(value)
}

/// `exec [command [argument...]]`: replaces the shell with `command`. When that fails, the shell
/// exits with 127 or 126.
fn exec(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    if args.is_empty() {
        return Ok(0);
    }
    let program = program(sh, args);
    Err(Flow::Exit(exec_external(src, offset, &program)))
}

/// `exit [n]`: the shell exits with `n` modulo 256, or with the last status.
fn exit(sh: &Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    Err(status_operand(sh, src, offset, "exit", args).map_or_else(|flow| flow, Flow::Exit))
}

/// The status that the first operand of `exit` or `return` gives: the last status when there is
/// no operand. A bad number ends the shell with 2.
fn status_operand(
    sh: &Shell,
    src: &str,
    offset: usize,
    name: &str,
    args: &[Vec<u8>],
) -> Result<u8, Flow> {
    let Some(arg) = args.first() else {
        return Ok(sh.status);
    };
    parse_status(arg).ok_or_else(|| {
        report(src, offset, format_args!("{name}: {}: bad number", String::from_utf8_lossy(arg)));
        Flow::Exit(2)
    })
}

/// The value of a non-empty run of decimal digits, modulo 256.
fn parse_status(arg: &[u8]) -> Option<u8> {
    if arg.is_empty() {
        return None;
    }
    arg.iter().try_fold(0_u8, |acc, &b| {
        let digit = b.is_ascii_digit().then(|| b - b'0')?;
        Some(acc.wrapping_mul(10).wrapping_add(digit))
    })
}
