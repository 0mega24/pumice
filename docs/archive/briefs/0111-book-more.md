# 0111: the pumice book, part 2 (B2)

## Goal

B1 made the book (`docs/book/`) and its first chapters. B2 writes the five draft chapters of `SUMMARY.md`: plugins,
data and SQL, agent mode, restricted profiles, and control of a running shell. After B2, the book has no draft entry.

## Design

1. **Chapters** (`docs/book/src/`), in the tone of the B1 chapters (lively, short paragraphs, real commands with real
   output; not spec prose). Replace each draft entry `- [Title]()` in `SUMMARY.md` with its file:
   - `config/plugins.md`: `psh.plugin` and `psh.use`, a local plugin folder (`examples/plugin/`), the manifest keys
     that `loader.lua` reads, where downloads go, and the rules: plugins load only in interactive mode, and pumice never
     runs a binary from a download (0015);
   - `data.md`: `|>` and why `|` stays a byte pipe (0004), the data commands, JSON and CSV in and out, SQL, table
     themes and `psh.table`. Say once at the top that this needs the `data` feature (the `psh-full` packages);
   - `agent.md`: `psh --agent`: no startup files and no plugins, the JSON error lines and the trace, with one real
     error and one real trace (0012). Show the schema keys as they are; they are a contract;
   - `restricted.md`: restricted profiles for admins: root-owned policy files only, the TOML format from
     `examples/restricted.toml`, the layers (Landlock, seccomp, namespaces) and what a user cannot change (0002, 0013).
     The NixOS module option for profiles (`nix/nixos-module.nix`);
   - `ipc.md`: `psh --ctl`: the socket exists only in interactive mode and accepts only the same uid (0014); the
     commands with one example each.
2. **Proof.** Extend the B1 book test (`crates/psh/tests/cli.rs`, `the_book_lua_reference_stays_valid`) so that the
   ```lua blocks of `config/plugins.md` load too, by a loop over the two files (no copied body). Lua blocks that need
   the `data` feature use the same filter as the README sample. Other chapters: real output pasted, no new test.
3. **Links.** The repo is private, so do not link files in `spec/`. Say each rule of a decision in plain words.

Not in B2 (YAGNI): hosting, a Pages workflow, search tuning, a theme, generated docs, new behavior. If a command does
not do what the decision says, write it in the report; do not fix Rust code in this slice.

Budget: docs about 700 lines in total; Rust test about 10 lines.

## Your role: one worker on dev-01

One worker, in the `tdm` space `book-more` on dev-01, branch `book-more`. Start no other agents. Commit and push the
branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-book-more.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to an
earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main into
the branch. Make file edits with the Edit or Write tool, not shell heredocs. Quote paths in `rm`
(`rm -f -- "${d:?}"/x`) and put no command substitution in an `rm` line. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never for a pattern that a clean run may not print.
Run tests that start psh in a pty through `~/.config/herdr-core/sigclear setsid -w`.

## Constraints

- No Rust source change; only the test. No new crate, no flake input.
- Every command shown with output is run with the `--features data` build of this branch in a scratch `HOME`
  (`mktemp -d`); paste the real output. No real user names or paths in shown output (use `/home/you`). Never print the
  environment or a secret. Never run `psh --init-config` or a plugin install with the real `HOME`.
- Restricted mode needs root-owned files: show the commands, and run them only where you can without `sudo` changes to
  the VM; if you cannot run one, say so in the report and mark it in the chapter as not run.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, `.config/` or `.github/`.
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- `make book` builds with no warning and `SUMMARY.md` has no draft entry; `make quick` passes.
- The book test was red with a wrong call in `config/plugins.md` (try one, then remove it) and is green;
  `cargo nextest run -p psh --features data --test cli` passes. The branch is pushed.
- The report lists each chapter with its line count, each command shown with output and where it ran, the commands not
  run and why, and each place where the code and a decision do not agree.
