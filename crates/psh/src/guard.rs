//! The footgun guard: refuses a few commands that are wrong almost every time.

use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write as _};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileTypeExt, MetadataExt};

use psh_syntax::{
    Command, CompoundCommand, FunctionDefinition, Join, Redirect, RedirectKind, RedirectOp, Span,
};

use crate::assist::is_source;
use crate::builtin::{COMMAND_OPTIONS, cd, split_options};
use crate::bytes::lines_for;
use crate::exec;
use crate::shell::{Shell, json_error, position};

/// The root and the top-level system folders.
const SYSTEM: [&[u8]; 16] = [
    b"/", b"/bin", b"/boot", b"/dev", b"/etc", b"/home", b"/lib", b"/lib64", b"/opt", b"/proc",
    b"/root", b"/sbin", b"/srv", b"/sys", b"/usr", b"/var",
];

fn on(sh: &Shell) -> bool {
    sh.options.guard && !sh.unguarded
}

/// True when the guard refuses the command `argv`; the message is written.
pub(crate) fn command(sh: &Shell, src: &str, offset: usize, argv: &[Vec<u8>]) -> bool {
    if !on(sh) {
        return false;
    }
    let Some(rule) = rule(sh, argv) else { return false };
    refuse(src, offset, rule, &String::from_utf8_lossy(&argv.join(&b' ')));
    true
}

/// True when the guard refuses `redirect` to the file `path`; the message is written.
pub(crate) fn redirect(sh: &Shell, src: &str, redirect: &Redirect, path: &[u8]) -> bool {
    use RedirectOp::{Append, AppendBoth, Both, Clobber, Output, ReadWrite};

    let writes = matches!(
        redirect.kind,
        RedirectKind::File(Output | Append | Clobber | ReadWrite | Both | AppendBoth, _)
    );
    if !on(sh) || !writes || block_device(path).is_none() {
        return false;
    }
    refuse(src, redirect.span.start, "block-device", text(src, redirect.span));
    true
}

/// True when the guard refuses `definition`; the message is written.
pub(crate) fn definition(sh: &Shell, src: &str, definition: &FunctionDefinition) -> bool {
    if !on(sh) || !forks(src, &definition.name, &definition.body, false) {
        return false;
    }
    refuse(src, definition.span.start, "fork-bomb", text(src, definition.span));
    true
}

fn text(src: &str, span: Span) -> &str {
    src.get(span.start..span.end).unwrap_or_default()
}

/// Writes the refusal: a JSON error line of the kind `guard`, whose message is the rule, or a text.
fn refuse(src: &str, offset: usize, rule: &str, command: &str) {
    if !json_error("guard", position(src, offset), command, 1, rule) {
        let line = format!("psh: guard: {rule}: {command}; use 'unguarded' to run it\n");
        // A diagnostic that can not be written has nowhere else to go.
        drop(io::stderr().write_all(&lines_for(2, line.as_bytes())));
    }
}

/// The words from the name of the program: those after `command` and `exec` and their options.
/// `None` when `command` does not run it.
pub(crate) fn program_words(argv: &[Vec<u8>]) -> Option<&[Vec<u8>]> {
    let mut words = argv;
    loop {
        words = match words.split_first() {
            Some((first, rest)) if first == b"command" => {
                let (letters, rest) = split_options(rest, COMMAND_OPTIONS).ok()?;
                if letters.iter().any(|&letter| letter != b'p') {
                    return None;
                }
                rest
            }
            // `exec` takes `--` only.
            Some((first, rest)) if first == b"exec" => split_options(rest, b"").ok()?.1,
            _ => return Some(words),
        };
    }
}

/// The rule that refuses the command `argv`.
fn rule(sh: &Shell, argv: &[Vec<u8>]) -> Option<&'static str> {
    let (program, operands) = program_words(argv)?.split_first()?;
    let name = program.rsplit(|&b| b == b'/').next()?;
    let words = operands.iter().map(Vec::as_slice);
    match name {
        b"rm" => hits_system(sh, words, true).then_some("rm-root"),
        b"chmod" | b"chown" | b"chgrp" => hits_system(sh, words, false).then_some("chmod-root"),
        b"dd" => words
            .filter_map(|word| word.strip_prefix(b"of="))
            .any(|path| block_device(path).is_some())
            .then_some("block-device"),
        _ if name.starts_with(b"mkfs") => {
            words.filter_map(block_device).any(mounted).then_some("block-device")
        }
        _ => None,
    }
}

/// True for a recursive change of the root, a system folder or `HOME` by the arguments `args` of
/// `rm`, `chmod`, `chown` or `chgrp`, and for `rm --no-preserve-root` with an operand. Only `rm`
/// has `-r` for `-R`: it is a mode of `chmod`. Only the others have `--reference`, whose argument
/// is not changed.
fn hits_system<'a>(sh: &Shell, mut args: impl Iterator<Item = &'a [u8]>, rm: bool) -> bool {
    let (mut options, mut recursive, mut unprotected, mut referenced) = (true, false, false, false);
    let mut operands = Vec::new();
    while let Some(arg) = args.next() {
        match arg {
            b"--" if options => options = false,
            b"--recursive" if options => recursive = true,
            b"--no-preserve-root" if options => unprotected = rm,
            b"--reference" if options && !rm => referenced = args.next().is_some(),
            [b'-', b'-', ..] if options => {
                referenced |= !rm && arg.starts_with(b"--reference=");
            }
            [b'-', letters @ ..] if options && !letters.is_empty() => {
                recursive |= letters.contains(&b'R') || rm && letters.contains(&b'r');
            }
            _ => operands.push(arg),
        }
    }
    // Without `--reference`, the first operand of the others is the mode or the owner: in `/`,
    // the owner `root` is not the folder. A path from the root is not one of these.
    let first = operands.first().is_some_and(|first| !first.starts_with(b"/"));
    let skipped = usize::from(!rm && !referenced && first && operands.len() > 1);
    let system = operands.iter().skip(skipped).any(|path| protected(sh, path));
    recursive && system || unprotected && !operands.is_empty()
}

/// True when `path`, relative to the working folder and with `.` and `..` resolved by text, is a
/// system folder or `HOME`. No link is followed: `rm -r link` removes the link.
fn protected(sh: &Shell, path: &[u8]) -> bool {
    // An empty operand names no file.
    if path.is_empty() {
        return false;
    }
    let Some(path) = cd::logical(&sh.cwd, path) else { return false };
    let home = sh.var(b"HOME").filter(|home| home.starts_with(b"/"));
    SYSTEM.contains(&path.as_slice()) || home.and_then(|home| cd::logical(b"/", home)) == Some(path)
}

/// The device number of `path`, when it is a block device.
fn block_device(path: &[u8]) -> Option<u64> {
    let found = fs::metadata(OsStr::from_bytes(path)).ok()?;
    found.file_type().is_block_device().then(|| found.rdev())
}

/// True when the block device `device` is mounted.
fn mounted(device: u64) -> bool {
    let mounts = fs::read("/proc/self/mounts").unwrap_or_default();
    mounts
        .split(|&b| b == b'\n')
        .filter_map(|line| line.split(|&b| b == b' ').next())
        .any(|source| source.starts_with(b"/") && block_device(source) == Some(device))
}

/// True when `body` calls the function `name` as a command of a pipeline of two or more, or in a
/// background list. A call inside a compound command of a pipeline does not count: a walk such as
/// `ls | while read d; do walk "$d"; done` ends.
fn forks(src: &str, name: &str, body: &CompoundCommand, background: bool) -> bool {
    exec::lists(&body.kind).into_iter().flat_map(|list| &list.items).any(|item| {
        let background = background || item.asynchronous;
        let rest = item.and_or.rest.iter().map(|(_, pipeline)| pipeline);
        std::iter::once(&item.and_or.first).chain(rest).any(|pipeline| {
            let forked = background || pipeline.commands.len() > 1;
            // A row source before `|>` is the source, never the function.
            let sourced = pipeline.joins.first() == Some(&Join::Data) && is_source(name);
            pipeline.commands.iter().enumerate().any(|(at, command)| match command {
                Command::Simple(simple) => {
                    let word = exec::command_word(simple);
                    let first_source = at == 0 && sourced;
                    forked && !first_source && word.is_some_and(|word| word.unquoted(src) == name)
                }
                Command::Compound(inner) => forks(src, name, inner, background),
                Command::Function(_) => false,
            })
        })
    })
}
