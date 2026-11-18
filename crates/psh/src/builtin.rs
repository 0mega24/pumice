//! Built-in utilities (XCU 2.15).

mod vars;

use crate::exec::{exec_external, search};
use crate::shell::{Exec, Flow, Shell, report};
use vars::Attribute;

/// A built-in utility. All of these are special built-ins (XCU 2.15): the command search finds
/// them before `PATH`, and an error in one makes a non-interactive shell exit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Builtin {
    Colon,
    Exec,
    Exit,
    Export,
    Readonly,
    Set,
    Shift,
    Unset,
}

impl Builtin {
    pub(crate) fn find(name: &[u8]) -> Option<Self> {
        match name {
            b":" => Some(Self::Colon),
            b"exec" => Some(Self::Exec),
            b"exit" => Some(Self::Exit),
            b"export" => Some(Self::Export),
            b"readonly" => Some(Self::Readonly),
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
            Self::Colon => Ok(0),
            Self::Exec => exec(sh, src, offset, operands),
            Self::Exit => exit(sh, src, offset, operands),
            Self::Export => vars::declare(sh, src, offset, Attribute::Export, operands),
            Self::Readonly => vars::declare(sh, src, offset, Attribute::Readonly, operands),
            Self::Set => vars::set(sh, src, offset, operands),
            Self::Shift => vars::shift(sh, src, offset, operands),
            Self::Unset => vars::unset(sh, src, offset, operands),
        }
    }
}

/// `exec [command [argument...]]`: replaces the shell with `command`. When that fails, the shell
/// exits with 127 or 126.
fn exec(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let Some(name) = args.first() else {
        return Ok(0);
    };
    let path = search(sh, name);
    let envp = sh.environment();
    Err(Flow::Exit(exec_external(src, offset, path.as_deref(), args, &envp)))
}

/// `exit [n]`: the shell exits with `n` modulo 256, or with the last status.
fn exit(sh: &Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let Some(arg) = args.first() else {
        return Err(Flow::Exit(sh.status));
    };
    let Some(status) = parse_status(arg) else {
        report(src, offset, format_args!("exit: {}: bad number", String::from_utf8_lossy(arg)));
        return Err(Flow::Exit(2));
    };
    Err(Flow::Exit(status))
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
