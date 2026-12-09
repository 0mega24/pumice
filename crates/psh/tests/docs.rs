//! The docs table is the one source of `help`, the usage errors, the book reference and the man
//! page: its examples run, its names match the built-ins and the generated files match it.

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;
#[path = "../src/builtin/docs.rs"]
mod docs;

use std::fmt::Write as _;
use std::path::Path;

use common::{TempDir, run_in, stdout};
use docs::{DOCS, Doc, Kind};

/// The built-ins with no row yet; the next slices empty it.
const TODO: &[&str] = &[
    ".",
    ":",
    "[",
    "alias",
    "bg",
    "break",
    "builtin",
    "command",
    "compgen",
    "compopt",
    "continue",
    "dirs",
    "doc",
    "echo",
    "eval",
    "exec",
    "exit",
    "false",
    "fc",
    "fg",
    "getopts",
    "history",
    "is-interactive",
    "jobs",
    "let",
    "local",
    "lua",
    "mapfile",
    "plugin",
    "popd",
    "print",
    "printf",
    "pushd",
    "read",
    "readarray",
    "readonly",
    "return",
    "set",
    "setopt",
    "shift",
    "shopt",
    "source",
    "test",
    "times",
    "timings",
    "trap",
    "true",
    "type",
    "typeset",
    "umask",
    "unalias",
    "unguarded",
    "unset",
    "unsetopt",
    "wait",
];

const KINDS: [(Kind, &str); 5] = [
    (Kind::Special, "Special built-ins"),
    (Kind::Posix, "POSIX built-ins"),
    (Kind::Bash, "Bash built-ins"),
    (Kind::Zsh, "Zsh built-ins"),
    (Kind::Data, "Data commands"),
];

const BOOK: &str = "../../docs/book/src";
const MAN: &str = "../../man/psh.1";

#[test]
fn docs_table() {
    let compgen = stdout(&run_in(&TempDir::new(), &[], "compgen -b"));
    let mut builtins: Vec<&str> = compgen.lines().collect();
    builtins.sort_unstable();
    let mut named: Vec<&str> = DOCS
        .iter()
        .filter(|doc| doc.kind != Kind::Data)
        .map(|doc| doc.name)
        .chain(TODO.iter().copied())
        .collect();
    named.sort_unstable();
    assert_eq!(named, builtins, "rows and TODO against compgen -b");

    for doc in DOCS.iter().filter(|doc| cfg!(feature = "data") || doc.kind != Kind::Data) {
        for &(script, want) in doc.examples {
            let out = run_in(&TempDir::new(), &[], script);
            assert_eq!(stdout(&out), want, "example of {}: {script:?}", doc.name);
        }
    }

    let summary =
        DOCS.iter().fold(String::from("- [Commands](reference/index.md)\n"), |mut list, doc| {
            let _ = writeln!(list, "  - [{}](reference/{}.md)", doc.name, file(doc));
            list
        });
    let man = DOCS.iter().filter(|doc| doc.kind != Kind::Data).map(man_entry).collect::<String>();
    let mut files: Vec<(String, String)> =
        DOCS.iter().map(|doc| (format!("{BOOK}/reference/{}.md", file(doc)), page(doc))).collect();
    files.push((format!("{BOOK}/reference/index.md"), index()));
    files.push(marked(
        &format!("{BOOK}/SUMMARY.md"),
        "<!-- docs:begin -->\n",
        "<!-- docs:end -->",
        &summary,
    ));
    files.push(marked(
        MAN,
        ".\\\" docs:begin\n",
        ".\\\" docs:end",
        &format!(".SH BUILT-IN COMMANDS\n{man}"),
    ));
    let write = std::env::var_os("PSH_DOCS_WRITE").is_some();
    for (path, want) in files {
        if write {
            std::fs::create_dir_all(Path::new(&path).parent().unwrap()).unwrap();
            std::fs::write(&path, want).unwrap();
        } else {
            let have = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(have == want, "{path} does not match the docs table: run make docs");
        }
    }
}

/// The file name of a row's page: a name with a space, `from ssv`, gets a hyphen.
fn file(doc: &Doc) -> String {
    doc.name.replace(' ', "-")
}

/// The book page of a row.
fn page(doc: &Doc) -> String {
    let mut text = format!("# {}\n\n`{}`\n\n{}\n", doc.name, doc.usage, doc.summary);
    if !doc.options.is_empty() {
        text.push_str("\n| Option | Meaning |\n|---|---|\n");
        for (option, meaning) in doc.options {
            let _ = writeln!(text, "| `{option}` | {meaning} |");
        }
    }
    if !doc.examples.is_empty() {
        text.push_str("\n## Examples\n");
        for (script, out) in doc.examples {
            let _ = write!(text, "\n```console\n$ {script}\n{out}```\n");
        }
    }
    text
}

/// The book page that lists the rows by kind.
fn index() -> String {
    let mut text = String::from("# Command reference\n");
    for (kind, title) in KINDS {
        let rows: Vec<&Doc> = DOCS.iter().filter(|doc| doc.kind == kind).collect();
        if rows.is_empty() {
            continue;
        }
        let _ = write!(text, "\n## {title}\n\n| Command | Summary |\n|---|---|\n");
        for doc in rows {
            let _ = writeln!(text, "| [{}]({}.md) | {} |", doc.name, file(doc), doc.summary);
        }
    }
    text
}

/// The man page entry of a row.
fn man_entry(doc: &Doc) -> String {
    let roff = |text: &str| text.replace('\\', "\\e").replace('-', "\\-").replace('`', "");
    let mut text = format!(".TP\n.B {}\n{}\n", roff(doc.usage), roff(doc.summary));
    if !doc.options.is_empty() {
        text.push_str(".RS\n");
        for (option, meaning) in doc.options {
            let _ = write!(text, ".TP\n.B {}\n{}\n", roff(option), roff(meaning));
        }
        text.push_str(".RE\n");
    }
    text
}

/// The file `path` with the text between `begin` and `end` replaced by `block`.
fn marked(path: &str, begin: &str, end: &str, block: &str) -> (String, String) {
    let have = std::fs::read_to_string(path).unwrap();
    let (head, rest) = have.split_once(begin).expect(begin);
    let (_, tail) = rest.split_once(end).expect(end);
    (path.to_owned(), format!("{head}{begin}{block}{end}{tail}"))
}
