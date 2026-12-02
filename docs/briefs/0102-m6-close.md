# 0102: close M6 (a README recording of `|>`, the line count, the bench)

bd: psh-fz2

## Goal

Each M6 checklist line has its proof. The README still shows `|>` as a mockup under "Where it's going". Replace it with a
real recording under "Works today", in the style of the other demos (`docs/demo/*.tape`, the public docs tone: lively,
short, real). Then give the numbers for the milestone exit: the Rust line count and the bench.

## Design

1. `docs/demo/data.tape`, with the settings of `docs/demo/habits.tape` (font, size, theme, typing speed), recorded with
   `make build && nix develop -c nix shell nixpkgs#vhs -c vhs docs/demo/data.tape`. Build with the `data` feature if the
   default debug build does not have it. About 20 to 30 seconds. Show, in an interactive psh:
   - `ps aux |> from ssv -m 1 |> where %CPU > 10 |> select PID COMMAND %CPU` (or a `where` that is sure to show rows on the
     recording machine), drawn as the table;
   - `sort` after a `|` is still `/usr/bin/sort` (one short line);
   - one `sql "..."` on a table;
   - a named table theme from the hidden `config.lua` (`psh.table { theme = ... }`), and `to md` or a JSON line to a pipe;
   - `psh --ctl query` from the same shell, or `psh --ctl set` that a second line shows took effect at the prompt.
   Set up `HOME` in a `mktemp -d` folder in the hidden part of the tape, as habits.tape does. The visible commands must look
   like what a user types.
2. README: move the `|>` paragraph to "Works today", after the locked-down demo, in two or three lively sentences, then the
   GIF with its alt text and the tape link, as the other demos do. If "Where it's going" is then empty, delete the section.
   Delete the mockup files and the `mockups.py` parts only if nothing references them any more (`rg`, also docs/briefs are
   history and do not count); else leave them.
3. Read the last frame of the GIF yourself (it is an image) and check each step shows what it claims.
4. Rust line count: code lines (no blank lines, no comments) of `crates/*/src/**/*.rs`, without files named `tests.rs` and
   without `tests/` folders. Give the command and the number (M5: 23,473).
5. Bench on dev-02: `make bench LOWPRIO=0`, then `make bench-check`. Give each line of the check. Do not change
   `bench/baseline.json`. If the check fails, report it and stop; do not try to fix it.

## Your role: one worker on dev-02

One worker, in the `tdm` space `m6-close` on dev-02, branch `m6-close` (it has this brief and the status edits already).
Start no other agents. Commit (`docs(readme): ...`) and push the branch; never push `main`. Do not run `bd sync` or write
bd. Write your report to `~/reports/build-m6-close.md`, then stop.

## Constraints

- No code change, no new dependency in the flake (vhs comes from `nix shell nixpkgs#vhs`, as the other tapes say).
- Never print the environment or a secret, also not in the recording. Never use `sudo`, never write under `/etc`.
- Scratch folders through `mktemp -d` only. Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md.
- No `make check`: this branch changes no code. `make quick` is the check.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- `make quick` passes; the GIF and the tape are committed and pushed; the report names each step and what the last frame
  shows, the line count with its command, and the bench-check lines.
