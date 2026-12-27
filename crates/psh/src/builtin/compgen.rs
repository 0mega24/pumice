//! The completion of bash: `complete`, `compgen`, `compopt` and their part of the menu.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, Read};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::time::{Duration, Instant};

use psh_syntax::{STACK_RAN_OUT, Word, WordPart};

use super::vars::quote;
use super::{Builtin, jobs, search, shopt, write_out};
use crate::assist::{commands, files};
use crate::exec;
use crate::expand::{Mode, expand};
use crate::field::{Field, Origin};
use crate::param::quote_for_input;
use crate::pattern::Pattern;
use crate::redir::capture;
use crate::shell::{DEFAULT_IFS, Exec, Flow, Key, Options, Shell, Value, enough_stack, report};
use crate::{brace, bytes, lua};
use crate::{policy, subst, sys};

/// The names of `-o`, in the order that bash writes them.
const OPTIONS: [&str; 8] =
    ["bashdefault", "default", "dirnames", "filenames", "noquote", "nosort", "nospace", "plusdirs"];

/// The actions of `-A` with their letter, or a space, in the order that bash lists their names.
const ACTIONS: [(&str, u8); 24] = [
    ("alias", b'a'),
    ("arrayvar", b' '),
    ("binding", b' '),
    ("builtin", b'b'),
    ("disabled", b' '),
    ("enabled", b' '),
    ("export", b'e'),
    ("function", b' '),
    ("helptopic", b' '),
    ("hostname", b' '),
    ("job", b'j'),
    ("keyword", b'k'),
    ("running", b' '),
    ("setopt", b' '),
    ("shopt", b' '),
    ("signal", b' '),
    ("stopped", b' '),
    ("variable", b'v'),
    ("command", b'c'),
    ("file", b'f'),
    ("user", b'u'),
    ("group", b'g'),
    ("service", b's'),
    ("directory", b'd'),
];

/// The options that take a value, in the order that `complete -p` writes them after `-o` and `-A`.
const VALUED: &[u8] = b"WPSXCF";

/// The readline variables that bash-completion reads, with what the editor of psh does.
const READLINE: &str = "set completion-ignore-case off
set mark-directories on
set mark-symlinked-directories on
set match-hidden-files off
set show-all-if-ambiguous on
";

/// Names of [`OPTIONS`] or [`ACTIONS`].
type Names = BTreeSet<&'static str>;

/// The matches, or `None` when a function asks for a new lookup of the spec (status 124).
type Found = Option<Vec<Vec<u8>>>;

/// A spec, the letters of other options, and the operands.
type Parsed<'a> = (Spec, Vec<u8>, &'a [Vec<u8>]);

/// How the words of a command are completed.
#[derive(Debug, Default, Clone)]
pub(crate) struct Spec {
    actions: Names,
    options: Names,

    /// The values of `VALUED` by letter.
    values: BTreeMap<u8, Vec<u8>>,
}

/// What a spec is for.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Target {
    Command(Vec<u8>),

    /// `-D`, `-E` or `-I`: the letter.
    Special(u8),
}

/// The specs of the shell, and the options of the completion that runs, which `compopt` changes.
#[derive(Debug, Default)]
pub(crate) struct Completions {
    specs: BTreeMap<Target, Rc<Spec>>,
    running: Option<Names>,
}

/// What a completion function or command sees.
struct Request {
    /// The command, the word to complete and the word before it.
    args: [Vec<u8>; 3],

    /// `COMP_WORDS`: the last one is `COMP_CWORD`.
    words: Vec<Vec<u8>>,

    /// `COMP_LINE`, to the cursor.
    line: Vec<u8>,
}

/// An option: its sign, its letter and its value, if it takes one.
type Given = (u8, u8, Vec<u8>);

/// The options of `args` with a letter in `valid`, and the operands. As [`super::options`], but
/// the letters in `valued` take a value, and `compopt` has `+` as a sign.
pub(super) fn given<'a>(
    src: &str,
    offset: usize,
    name: &str,
    args: &'a [Vec<u8>],
    (valid, valued): (&[u8], &[u8]),
) -> Option<(Vec<Given>, &'a [Vec<u8>])> {
    let (mut found, mut rest) = (Vec::new(), args);
    while let Some((arg, tail)) = rest.split_first() {
        let (sign, mut letters) = match arg.as_slice() {
            b"--" => return Some((found, tail)),
            [b'+', letters @ ..] if name == "compopt" => (b'+', letters),
            [b'-', letters @ ..] if !letters.is_empty() => (b'-', letters),
            _ => break,
        };
        rest = tail;
        while let Some((&letter, more)) = letters.split_first() {
            let shown = char::from(letter);
            if !valid.contains(&letter) {
                report(src, offset, format_args!("{name}: Illegal option -{shown}"));
                return None;
            }
            letters = more;
            let mut value = Vec::new();
            if valued.contains(&letter) {
                if more.is_empty() {
                    let Some((next, after)) = rest.split_first() else {
                        report(src, offset, format_args!("{name}: -{shown} requires an argument"));
                        return None;
                    };
                    (value, rest) = (next.clone(), after);
                } else {
                    (value, letters) = (more.to_vec(), &[]);
                }
            }
            found.push((sign, letter, value));
        }
    }
    Some((found, rest))
}

/// The entry of `names` for the value of `-o` or `-A`.
fn known(
    src: &str,
    offset: usize,
    command: &str,
    mut names: impl Iterator<Item = &'static str>,
    value: &[u8],
) -> Option<&'static str> {
    let found = names.find(|name| name.as_bytes() == value);
    if found.is_none() {
        let value = String::from_utf8_lossy(value);
        report(src, offset, format_args!("{command}: {value}: invalid name"));
    }
    found
}

/// What `args` gives; `other` has the letters that are not of a spec.
fn parse<'a>(
    src: &str,
    offset: usize,
    command: &str,
    args: &'a [Vec<u8>],
    other: &[u8],
) -> Option<Parsed<'a>> {
    let valued = [b"oA", VALUED].concat();
    let valid = [b"abcdefgjksuv", &valued[..], other].concat();
    let (options, operands) = given(src, offset, command, args, (&valid, &valued))?;
    let (mut spec, mut letters) = (Spec::default(), Vec::new());
    for (_, letter, value) in options {
        let names = ACTIONS.iter().map(|action| action.0);
        if letter == b'o' {
            spec.options.insert(known(src, offset, command, OPTIONS.into_iter(), &value)?);
        } else if letter == b'A' {
            spec.actions.insert(known(src, offset, command, names, &value)?);
        } else if let Some(action) = ACTIONS.iter().find(|action| action.1 == letter) {
            spec.actions.insert(action.0);
        } else if VALUED.contains(&letter) {
            drop(spec.values.insert(letter, value));
        } else {
            letters.push(letter);
        }
    }
    Some((spec, letters, operands))
}

/// The first line of the spec files that psh writes; it only replaces files that have it.
const GENERATED: &[u8] = b"-- generated by psh\n";

/// The standard output of `name --help`, found in `path`, with no input, at most 256 KiB, ended after 3 s.
fn help_text(name: &OsStr, path: &[u8]) -> io::Result<Vec<u8>> {
    let mut command = Command::new(name);
    command
        .arg("--help")
        .env("PATH", OsStr::from_bytes(path))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = sys::as_program(|| command.spawn())?;
    let out = child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
    // A reader that stops at the cap closes the pipe, so a program that writes more ends by SIGPIPE.
    let reader = std::thread::spawn(move || {
        let mut text = Vec::new();
        out.take(256 * 1024).read_to_end(&mut text).map(|_| text)
    });
    let end = Instant::now() + Duration::from_secs(3);
    while child.try_wait()?.is_none() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
    }
    drop(child.kill());
    drop(child.wait());
    reader.join().unwrap_or_else(|_| Err(io::ErrorKind::Other.into()))
}

/// `complete --from-help name`: writes the spec of the flags in the `--help` text of the command
/// `name` to the folder of the generated specs. Runs only the command that the user names.
fn from_help(sh: &mut Shell, src: &str, offset: usize, name: &[u8]) -> u8 {
    let fail = |why: &dyn std::fmt::Display| {
        report(src, offset, format_args!("complete: --from-help {}: {why}", name.escape_ascii()));
        1
    };
    let data = sh.xdg_dir(b"XDG_DATA_HOME", ".local/share").filter(|_| !sh.options.restricted);
    let Some(data) = data else { return fail(&"no data folder or restricted mode") };
    if name.is_empty() || name.starts_with(b"-") || name.contains(&b'/') {
        return fail(&"not a command name");
    }
    let text = match help_text(OsStr::from_bytes(name), sh.var(b"PATH").unwrap_or_default()) {
        Ok(text) => text,
        Err(err) => return fail(&err),
    };
    let source = match lua::help_spec(sh, &text) {
        Ok(Ok(Some(source))) => source,
        Ok(Ok(None)) => return fail(&"no flags found"),
        Ok(Err(text)) => return fail(&text),
        Err(_) => return 1,
    };
    let file = data.join("pumice/generated").join(OsStr::from_bytes(&[name, b".lua"].concat()));
    if fs::read(&file).is_ok_and(|old| !old.starts_with(GENERATED)) {
        return fail(&"the spec file exists and was not generated by psh");
    }
    match fs::create_dir_all(data.join("pumice/generated")).and_then(|()| fs::write(&file, source))
    {
        Ok(()) => 0,
        Err(err) => fail(&err),
    }
}

/// `complete [-DEI] [option...] [name...]` sets the specs of the commands, `-p` writes them as
/// commands and `-r` removes them. With no operand it writes them all.
pub(super) fn complete(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    if let [flag, name] = args
        && flag == b"--from-help"
    {
        return from_help(sh, src, offset, name);
    }
    let Some((spec, letters, operands)) = parse(src, offset, "complete", args, b"prDEI") else {
        return 2;
    };
    let print = args.is_empty() || letters.contains(&b'p');
    let remove = letters.contains(&b'r');
    let special = letters.iter().filter(|letter| b"DEI".contains(letter));
    let mut targets: Vec<Target> = special.map(|&letter| Target::Special(letter)).collect();
    if targets.is_empty() {
        targets = operands.iter().cloned().map(Target::Command).collect();
    }
    let specs = &mut sh.completions.specs;
    if targets.is_empty() {
        if !(print || remove) {
            report(src, offset, "complete: usage: complete [option...] name...");
            return 2;
        }
        if remove && !print {
            specs.clear();
            return 0;
        }
        targets = specs.keys().cloned().collect();
    }
    let (mut text, mut status) = (Vec::new(), 0);
    for target in targets {
        let old = if print {
            specs.get(&target).map(|old| text.extend(line(&target, old)))
        } else if remove {
            specs.remove(&target).map(drop)
        } else {
            drop(specs.insert(target.clone(), Rc::new(spec.clone())));
            continue;
        };
        if old.is_none() && (print || remove) {
            status = missing(src, offset, "complete", &target);
        }
    }
    status.max(write_out(src, offset, "complete", &text))
}

fn missing(src: &str, offset: usize, command: &str, target: &Target) -> u8 {
    let name = match target {
        Target::Command(name) => String::from_utf8_lossy(name).into_owned(),
        Target::Special(letter) => format!("-{}", char::from(*letter)),
    };
    report(src, offset, format_args!("{command}: {name}: no completion specification"));
    1
}

/// The `complete` command that makes `spec`.
fn line(target: &Target, spec: &Spec) -> Vec<u8> {
    let mut out = b"complete".to_vec();
    for option in &spec.options {
        out.extend([b" -o ", option.as_bytes()].concat());
    }
    let actions = ACTIONS.iter().filter(|action| spec.actions.contains(action.0));
    let (mut short, long): (Vec<&(&str, u8)>, Vec<_>) =
        actions.partition(|action| action.1 != b' ');
    short.sort_unstable_by_key(|action| action.1);
    for (_, letter) in short {
        out.extend([b' ', b'-', *letter]);
    }
    for (name, _) in long {
        out.extend([b" -A ", name.as_bytes()].concat());
    }
    for &letter in VALUED {
        let Some(value) = spec.values.get(&letter) else { continue };
        out.extend([b' ', b'-', letter, b' ']);
        if letter == b'F' { out.extend(quote_for_input(value)) } else { quote(value, &mut out) }
    }
    out.push(b' ');
    match target {
        Target::Command(name) => out.extend(quote_for_input(name)),
        Target::Special(letter) => out.extend([b'-', *letter]),
    }
    out.push(b'\n');
    out
}

/// `compgen [option...] [word]`: writes what the spec of the options gives for `word`.
pub(super) fn compgen(sh: &mut Shell, src: &str, offset: usize, given: &[Vec<u8>]) -> Exec {
    let Some((spec, _, operands)) = parse(src, offset, "compgen", given, b"") else {
        return Ok(2);
    };
    let word = operands.first().cloned().unwrap_or_default();
    let args = [b"compgen".to_vec(), word.clone(), Vec::new()];
    let request = Request { args, words: Vec::new(), line: Vec::new() };
    let mut found = generate(sh, &spec, &request)?.unwrap_or_default();
    let extra = fallback(&spec.options, &word, found.is_empty());
    found.extend(extra.into_iter().map(|file| no_slash(&file)));
    let text: Vec<u8> = found.iter().flat_map(|one| [one, &b"\n"[..]].concat()).collect();
    Ok(write_out(src, offset, "compgen", &text).max(u8::from(found.is_empty())))
}

/// `compopt [-o|+o option]... [name...]`: changes the options of the specs of the commands, or of
/// the completion that runs.
pub(super) fn compopt(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((given, names)) = given(src, offset, "compopt", args, (b"o", b"o")) else {
        return 2;
    };
    let mut changes = Vec::new();
    for (sign, _, value) in given {
        let Some(name) = known(src, offset, "compopt", OPTIONS.into_iter(), &value) else {
            return 2;
        };
        changes.push((name, sign == b'-'));
    }
    let apply = |options: &mut Names| {
        for &(name, on) in &changes {
            let _changed = if on { options.insert(name) } else { options.remove(name) };
        }
    };
    let Completions { specs, running } = &mut sh.completions;
    let mut status = 0;
    for target in names.iter().cloned().map(Target::Command) {
        match specs.get_mut(&target) {
            Some(spec) => apply(&mut Rc::make_mut(spec).options),
            None => status = missing(src, offset, "compopt", &target),
        }
    }
    match running {
        _ if !names.is_empty() => {}
        Some(options) => apply(options),
        None => {
            report(src, offset, "compopt: only in a completion function");
            status = 1;
        }
    }
    status
}

/// `bind -v` and `bind -V`: the readline variables of [`READLINE`], as commands.
pub(super) fn bind(src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    if let [form] = args
        && (form == b"-v" || form == b"-V")
    {
        return write_out(src, offset, "bind", READLINE.as_bytes());
    }
    let form = args.iter().find(|arg| *arg != b"-v" && *arg != b"-V");
    let form = form.map_or("this form".into(), |form| String::from_utf8_lossy(form));
    report(src, offset, format_args!("bind: {form}: only `bind -v` and `bind -V` are supported"));
    2
}

/// Keeps a flow that ends the shell, the line (130) or all levels; another one only gives no matches.
const fn fatal(flow: Flow) -> Result<(), Flow> {
    match flow {
        Flow::Return(_) | Flow::Fatal(_) | Flow::Discard => Ok(()),
        Flow::Error(status) if status != 130 => Ok(()),
        Flow::Error(_) | Flow::Exit(_) | Flow::Break(_) | Flow::Continue(_) | Flow::TooDeep => {
            Err(flow)
        }
    }
}

/// The matches of `spec`, in the order of bash.
fn generate(sh: &mut Shell, spec: &Spec, request: &Request) -> Result<Found, Flow> {
    let [_, word, _] = &request.args;
    let mut found = Vec::new();
    for (action, _) in ACTIONS.iter().filter(|action| spec.actions.contains(action.0)) {
        let mut names = list(sh, action, word);
        names.retain(|name| name.starts_with(word));
        names.sort_unstable();
        names.dedup();
        found.extend(names);
    }
    if let Some(text) = spec.values.get(&b'W') {
        match word_list(sh, text) {
            Ok(words) => found.extend(words.into_iter().filter(|one| one.starts_with(word))),
            Err(flow) => enough_stack().and_then(|()| fatal(flow))?,
        }
    }
    if let Some(function) = spec.values.get(&b'F') {
        let Some(reply) = call(sh, function, request)? else { return Ok(None) };
        found.extend(reply);
    }
    if let Some(command) = spec.values.get(&b'C') {
        let point = request.line.len();
        let mut code = b"export COMP_LINE=".to_vec();
        quote(&request.line, &mut code);
        code.extend([format!(" COMP_POINT={point}\n").as_bytes(), command].concat());
        let out = subst::helper(sh, with_args(code, request)).unwrap_or_default();
        let lines = out.split(|&b| b == b'\n').filter(|line| !line.is_empty());
        found.extend(lines.map(<[u8]>::to_vec));
    }
    if let Some(text) = spec.values.get(&b'X') {
        let (keep, text) = text.strip_prefix(b"!").map_or((false, &text[..]), |rest| (true, rest));
        let (mut pattern, mut escaped) = (Field::default(), false);
        for &b in text {
            if b == b'&' && !escaped {
                pattern.push(word, Origin::Quoted);
            } else {
                pattern.push(&[b], Origin::Literal);
            }
            escaped = b == b'\\' && !escaped;
        }
        let pattern = Pattern::new(&pattern, &sh.options);
        found.retain(|one| pattern.matches(one) == keep);
        enough_stack()?;
    }
    let [prefix, suffix] = b"PS".map(|l| spec.values.get(&l).map_or(&[][..], Vec::as_slice));
    Ok(Some(found.iter().map(|one| [prefix, one, suffix].concat()).collect()))
}

/// The names of `action`; the caller keeps the ones that start with `word`.
fn list(sh: &Shell, action: &str, word: &[u8]) -> Vec<Vec<u8>> {
    let text = String::from_utf8_lossy(word);
    let bytes = |name: &str| name.as_bytes().to_vec();
    let vars = |keep: &dyn Fn(&Value, bool) -> bool| {
        let set = sh
            .vars
            .iter()
            .filter(|(_, var)| var.value.as_ref().is_some_and(|value| keep(value, var.exported)));
        set.map(|(name, _)| name.clone()).collect()
    };
    let keywords = || search::KEYWORDS.into_iter().map(bytes);
    match action {
        "alias" => sh.aliases.keys().cloned().collect(),
        "arrayvar" => vars(&|value, _| !matches!(value, Value::Scalar(_))),
        "builtin" | "enabled" | "helptopic" => {
            Builtin::ALL.iter().map(|(name, _)| name.to_vec()).collect()
        }
        "command" => {
            commands(sh, &text).into_iter().map(String::into_bytes).chain(keywords()).collect()
        }
        "directory" => files(word)
            .into_iter()
            .filter(|file| file.ends_with(b"/"))
            .map(|file| no_slash(&file))
            .collect(),
        "export" => vars(&|_, exported| exported),
        "file" => files(word).into_iter().map(|file| no_slash(&file)).collect(),
        "function" => sh.functions.keys().cloned().collect(),
        "group" => column("/etc/group"),
        "job" | "running" | "stopped" => jobs::names(sh, action),
        "keyword" => keywords().collect(),
        "setopt" => Options::names().map(bytes).collect(),
        "shopt" => shopt::NAMES.into_iter().map(|(name, _)| bytes(name)).collect(),
        "signal" => sys::signals().map(|(_, name)| format!("SIG{name}").into_bytes()).collect(),
        "user" => column("/etc/passwd"),
        "variable" => vars(&|_, _| true),
        // psh has no list of the others.
        _ => Vec::new(),
    }
}

/// The first field of each line of a file such as `/etc/passwd`.
fn column(path: &str) -> Vec<Vec<u8>> {
    let text = fs::read(path).unwrap_or_default();
    let names = text.split(|&b| b == b'\n').filter_map(|line| line.split(|&b| b == b':').next());
    names.filter(|name| !name.is_empty()).map(<[u8]>::to_vec).collect()
}

/// A name of [`files`] as `compgen` writes it.
fn no_slash(file: &[u8]) -> Vec<u8> {
    file.strip_suffix(b"/").unwrap_or(file).to_vec()
}

/// The files that the options add: folders, or files when the spec has no matches (`empty`).
fn fallback(options: &Names, word: &[u8], empty: bool) -> Vec<Vec<u8>> {
    let has = |name| options.contains(name);
    let all = empty && (has("default") || has("bashdefault"));
    let mut found = Vec::new();
    if all || has("plusdirs") || empty && has("dirnames") {
        found = files(word);
        found.retain(|file| all || file.ends_with(b"/"));
        found.sort_unstable();
    }
    found
}

/// The parts of the shielded `text` between the bytes of `ifs`; a shielded byte is one of them.
fn split_shielded(text: &str, ifs: &[u8]) -> Vec<String> {
    let mut pieces = vec![String::new()];
    for c in text.chars() {
        let byte = bytes::byte(c).or_else(|| u8::try_from(c).ok().filter(u8::is_ascii));
        match byte.filter(|b| ifs.contains(b)) {
            Some(_) => pieces.push(String::new()),
            None => pieces.last_mut().into_iter().for_each(|piece| piece.push(c)),
        }
    }
    pieces
}

/// The words of `-W`: `text` is split at the characters of `IFS`, then each word is expanded, with
/// no pathname expansion.
fn word_list(sh: &mut Shell, text: &[u8]) -> Result<Vec<Vec<u8>>, Flow> {
    let shielded = bytes::encode(text);
    let src = &*shielded;
    let Some(list) = psh_syntax::parse_word_list(src) else {
        report("", 0, "compgen: -W: syntax error");
        return Err(Flow::Fatal(2));
    };
    let ifs = sh.var(b"IFS").unwrap_or(DEFAULT_IFS).to_vec();
    let mut words = vec![Vec::new()];
    for part in list.parts {
        let WordPart::Literal(at, literal) = &part else {
            words.last_mut().into_iter().for_each(|word| word.push(part.clone()));
            continue;
        };
        for (n, piece) in split_shielded(literal, &ifs).into_iter().enumerate() {
            if n > 0 {
                words.push(Vec::new());
            }
            if let Some(word) = words.last_mut().filter(|_| !piece.is_empty()) {
                word.push(WordPart::Literal(*at, piece));
            }
        }
    }
    let mut found = Vec::new();
    for parts in words.into_iter().filter(|parts| !parts.is_empty()) {
        for one in brace::words(sh, src, &Word { span: list.span, parts })?.iter() {
            for field in expand(sh, src, one, Mode::Pieces)? {
                found.extend(field.split(&ifs).into_iter().map(Field::into_bytes));
            }
        }
    }
    Ok(found)
}

/// `code` with the arguments of a completion function after it.
fn with_args(mut code: Vec<u8>, request: &Request) -> String {
    for arg in &request.args {
        code.push(b' ');
        quote(arg, &mut code);
    }
    String::from_utf8_lossy(&code).into_owned()
}

/// What the function `name` puts in `COMPREPLY`; `None` for the status 124.
fn call(sh: &mut Shell, name: &[u8], request: &Request) -> Result<Found, Flow> {
    let Some(function) = sh.functions.get(name).map(Rc::clone) else {
        let name = String::from_utf8_lossy(name);
        report("", 0, format_args!("completion: function {name} not found"));
        return Ok(Some(Vec::new()));
    };
    let vars = [&b"COMP_WORDS"[..], b"COMP_CWORD", b"COMP_LINE", b"COMP_POINT", b"COMPREPLY"];
    let saved = vars.map(|var| (var.to_vec(), sh.vars.remove(var)));
    // New variables are not read-only: the assignments can not fail.
    drop(sh.make_array(b"COMP_WORDS", false));
    for (index, word) in request.words.iter().enumerate() {
        drop(sh.set_element(b"COMP_WORDS", Some(Key::Index(index)), false, word.clone()));
    }
    let last = request.words.len().checked_sub(1).map_or("-1".to_owned(), |n| n.to_string());
    drop(sh.set_var(b"COMP_CWORD", last.into_bytes()));
    drop(sh.set_var(b"COMP_LINE", request.line.clone()));
    drop(sh.set_var(b"COMP_POINT", request.line.len().to_string().into_bytes()));
    let result = exec::call(sh, &function, &request.args);
    let reply = sh.vars.get(&b"COMPREPLY"[..]).and_then(|var| var.value.as_ref());
    let reply =
        reply.map_or_else(Vec::new, |v| v.values().into_iter().map(<[u8]>::to_vec).collect());
    for (var, old) in saved {
        sh.restore_var(&var, old);
    }
    match result {
        Ok(124) => Ok(None),
        Ok(_) => Ok(Some(reply)),
        Err(flow) => fatal(flow).map(|()| Some(Vec::new())),
    }
}

/// The spec of the command `name`: of the name or of its last component.
fn find(sh: &Shell, name: &str) -> Option<Rc<Spec>> {
    let specs = &sh.completions.specs;
    let get = |key: &str| specs.get(&Target::Command(key.as_bytes().to_vec()));
    let base = || name.rsplit_once('/').and_then(|(_, base)| get(base));
    get(name).or_else(base).filter(|_| !sh.options.posix).map(Rc::clone)
}

/// True when a spec of `complete` is for the command `name`.
pub(crate) fn has_spec(sh: &Shell, name: &str) -> bool {
    find(sh, name).is_some()
}

/// Runs `spec` with its output not shown and an empty input: the terminal is the editor's. `set -e`
/// has no effect, so that Tab does not end the shell. Gives the matches as [`generate`] does, and
/// the options after `compopt`.
fn quietly(sh: &mut Shell, spec: &Spec, request: &Request) -> Result<(Found, Names), Flow> {
    let outer = sh.completions.running.replace(spec.options.clone());
    let errexit = std::mem::replace(&mut sh.errexit_ignored, true);
    let mut found = Some(Vec::new());
    let ran = capture(sh, File::open("/dev/null").ok(), |sh| {
        found = generate(sh, spec, request)?;
        Ok(0)
    });
    sh.errexit_ignored = errexit;
    // No command waits for an error or a refusal of the completion.
    STACK_RAN_OUT.set(false);
    let _status = policy::settle("", 0, Ok(0));
    let options = std::mem::replace(&mut sh.completions.running, outer).unwrap_or_default();
    if let Ok((Err(flow), _)) = ran
        && !matches!(flow, Flow::TooDeep)
    {
        return Err(flow);
    }
    Ok((found, options))
}

/// The line of a command as a completion function sees it.
pub(crate) struct Line<'a> {
    pub(crate) text: &'a str,

    /// `COMP_WORDS`.
    pub(crate) pieces: Vec<String>,

    /// Where the last piece starts in the last word, or its end after a separator.
    pub(crate) from: usize,
}

/// The matches for `value`, the last word of the command `line`, and whether they can be sorted.
/// `None` when no spec is for the command.
pub(crate) fn menu(
    sh: &mut Shell,
    value: &str,
    Line { text: line, pieces, from }: &Line<'_>,
) -> Result<Option<(Vec<String>, bool)>, Flow> {
    let Some(name) = pieces.first() else { return Ok(None) };
    let (kept, current) = value.split_at_checked(*from).unwrap_or_default();
    let previous = pieces.iter().rev().nth(1).map_or("", String::as_str);
    let request = Request {
        args: [name, current, previous].map(|arg| arg.as_bytes().to_vec()),
        words: pieces.iter().map(|piece| piece.as_bytes().to_vec()).collect(),
        line: line.as_bytes().to_vec(),
    };
    let mut found = None;
    // A function that gives 124 may have set the spec: it is looked up once more.
    for _ in 0..2 {
        let default = || sh.completions.specs.get(&Target::Special(b'D')).map(Rc::clone);
        let Some(spec) = find(sh, name).or_else(|| default().filter(|_| !sh.options.posix)) else {
            break;
        };
        let (matches, options) = quietly(sh, &spec, &request)?;
        let done = matches.is_some();
        let names = matches.unwrap_or_default();
        let slash = options.contains("filenames")
            || ["file", "directory"].iter().any(|one| spec.actions.contains(one));
        let extra = fallback(&options, current.as_bytes(), names.is_empty());
        let mut all = Vec::new();
        for one in names.into_iter().filter_map(|one| String::from_utf8(one).ok()) {
            if !one.is_empty() && one.starts_with(current) {
                let end =
                    if slash && !one.ends_with('/') && Path::new(&one).is_dir() { "/" } else { "" };
                all.push(format!("{kept}{one}{end}"));
            }
        }
        // The menu holds text: a name that is not UTF-8 stays out of it (`compgen` keeps it).
        let extra = extra.into_iter().filter_map(|file| String::from_utf8(file).ok());
        all.extend(extra.map(|file| format!("{kept}{file}")));
        found = Some((all, !options.contains("nosort")));
        if done {
            break;
        }
    }
    Ok(found)
}
