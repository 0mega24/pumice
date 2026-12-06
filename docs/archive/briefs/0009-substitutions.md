# 0009: Substitutions (slice S3)

bd: psh-2h0.8

## Goal

`psh` runs command substitution (`$(..)` and backquotes), arithmetic expansion (`$((..))`, checked) and
tilde expansion, with the output and exit status of dash, everywhere a word is expanded: command words,
assignments, redirection targets and here-document bodies.

```sh
n=$(printf 'a\nb\n' | wc -l); echo "$n" `echo hi` $((n * 2 + 1)) ~ ~root
x=$((x = 5)); : $((y += x << 2)); echo "$x $y" $((x > 3 ? 1 : 0)); cd ~/src
cat <<EOF
today is $(date +%A), $((6 * 7))
EOF
```

## Your role: lead

You are an Opus lead. You may start up to 3 workers; this brief permits it. Same process as brief 0008
(read its "Your role" section): write the core first and commit it on branch `2h0.8`, split the rest into
jobs with sub-briefs `docs/briefs/0009.N-slug.md`, ask the user in this terminal to pick each worker's
model after `omega-usage --advice`, merge each job into `2h0.8`, and report with
`hc send <orchestrator>`. A sensible split: (1) command substitution, backquotes and the here-document
path; (2) the arithmetic evaluator; tilde expansion goes to whichever job is smaller.

## Files to read

- AGENTS.md, docs/known-issues.md, spec/decisions/0006, 0007, 0021, 0022, 0023, 0024
- POSIX.1-2024 XCU 2.6.1 (tilde), 2.6.3 (command substitution), 2.6.4 (arithmetic; and XBD for the C
  operators it names), 2.8.1 (expansion errors), 2.9.1 (`$?` of an assignment-only command)
- `crates/psh/src/` (all; about 2,500 lines), `crates/psh-syntax/src/tree.rs` (`WordPart`, `Backquoted`)

## Plan (implement this; do not redesign it)

Patterns to copy: the `expand_part` dispatch in `expand.rs`; `sys::spawn` and `wait` for children;
`shell::report` for errors; a later-slice feature stays one `unsupported` arm.

Command substitution:

- Fork a child with its standard output on a pipe; it runs the nested program with a copy of the state
  (0022). The parent reads to end of file, then waits; it never waits first (a full pipe would block the
  child). Remove trailing newlines. The bytes are `Origin::Expanded` when unquoted, `Quoted` inside
  double quotes.
- `$(..)` runs `Program` with the outer `src`. A backquote runs `Backquoted.program` with
  `Backquoted.text` as its source, because its spans are offsets into that text.
- An assignment-only command has the status of its last command substitution, else 0.
- Here-document bodies: route body parts through the same expansion code as other words (`Mode::Single`)
  and delete the second dispatch in `redir.rs` (about line 280-310).
- Expand redirection targets in the shell before `fork`, as dash does (bd psh-8jd).

Arithmetic:

- `psh-syntax` keeps the raw text (0021). Add one small public function there that parses a text as a
  double-quoted word (`$x`, `${..}`, `$(..)` and backquotes inside), so the word grammar has one source.
  `psh` expands that word with `Mode::Single`, then evaluates the result.
- The evaluator is own code in a new `arith.rs`: a recursive-descent parser over the bytes for the XCU
  2.6.4 operators (unary `+ - ~ !`, `* / %`, `+ -`, `<< >>`, comparisons, `== !=`, `& ^ |`, `&& ||`,
  `?:`, `=` and the compound assignments, parentheses; POSIX does not require `,`), decimal, octal
  (`0`) and hex (`0x`) constants, and variable names (an unset or empty variable is 0; a value that is
  not a number is an error). Values are `i64`. Every operation is checked: overflow, division or
  remainder by zero, and a shift out of range are expansion errors (XCU 2.8.1: a non-interactive shell
  exits with status 2). This is allowed because POSIX leaves overflow undefined; a Rust test shows it,
  since dash wraps.
- `&&`, `||` and `?:` do not evaluate the side that is not taken (assignments there have no effect).

Tilde:

- `~` and `~/..` give `HOME`; `~name` gives the home folder of that user (add the `user` feature to
  `nix`; the call goes in `sys.rs`). In assignments, after `=` and after each unquoted `:`. The result is
  `Origin::Quoted` (not split, not a pattern). A user that does not exist leaves the word unchanged.

Not in this slice (keep `unsupported`): pathname expansion, `case`, functions, loops (S4), `set -e` and
traps (S5), `$[..]` and `++`/`--` (not POSIX).

## Tests (0024 style)

- Suite cases under `tests/posix/2.6.1`, `2.6.3`, `2.6.4` and where they belong, recorded from dash with
  `make posix-record`, added to `tests/posix/must-pass.txt`. Cover: trailing newlines, nested and quoted
  substitutions, backquote escapes, `$?` after `x=$(false)`, substitution in a redirection target and in
  a here-document, each arithmetic operator with precedence, assignments, octal and hex, unset and
  non-numeric variables, division by zero, `~` in words and assignments.
- The evaluator: a table test in `arith/tests.rs` (expression, value or error).
- Rust tests through the binary only for what a suite case can not show (overflow is an error).
- Fill the Proof cells in docs/v1-checklist.md for command substitution, arithmetic and tilde.

## Constraints

- No new crate (a `nix` feature is fine). In `psh-syntax`, only the one function above.
- Keep it lean: plain functions, no trait for one type, no layer that only forwards. A rough budget is
  700 new source lines; say why if you need more.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal, as in S2.

## Done when:

- On branch `2h0.8`, once: `make check` and `nix build .#psh` pass, with zero missed mutants.
- The full `make posix`: give the own, smoosh and yash pass rates before (own 201/244, smoosh 25.3%,
  yash 4.3%) and after.
- Your report gives the source and test line counts before and after, each check you could not add, and
  any bd task you filed.
