# 0103: the full builds and the man page (M7 P1)

bd: psh-68c.1 (part: `psh-full`, the static `-full` builds, the man page)

## Goal

M7 starts. 0018 asks for `packages.psh-full` (native, with the `data` feature) and static `-full` builds, and a man page
that the release tarball and the distro packages (P2) install. Today the flake has `psh` and two static builds without
`data`, and there is no man page.

## Design

1. **Full builds.** In `flake.nix`, add `packages.psh-full` (as `psh`, with `cargoExtraArgs = "--features data"`, its own
   deps artifacts) and `psh-static-x86_64-full`, `psh-static-aarch64-full` (the `static` function with the feature). Give
   `static` one argument for the cargo arguments; do not copy it. `nix flake check` keeps checking `psh` only, as now.
   Do not add a check or a CI job.
2. **Man page.** `man/psh.1`, written by hand in plain roff (`man(7)` macros: `.TH`, `.SH`, `.TP`, `.B`, `.I`), no
   generator. Sections: NAME, SYNOPSIS, DESCRIPTION (the modes: interactive, script, `--agent`, restricted), OPTIONS (each
   option that `crates/psh/src/main.rs` accepts, also `-c`, `-s`, `-i`, `-o`, `--ctl`, `--version`), STARTUP FILES (the
   order of spec/decisions/0003, `--pure`), DATA (`|>` in the `-full` build, one example; `|` stays a byte pipe), ENVIRONMENT,
   FILES (`config.lua`, `.pshrc`, `/etc/pumice/restricted.d`, the IPC socket path), EXIT STATUS (also 124 for a timeout and
   the agent JSON errors), SEE ALSO. Each fact comes from the code or a decision record: read them, do not guess. Short:
   about 200 to 300 lines.
3. **Install.** Each Nix package installs the man page to `share/man/man1/psh.1` (`installShellFiles` and
   `installManPage` in `postInstall`). Add `/man/` to the source filter in `commonArgs`.
4. **Proof test.** One test in `crates/psh/tests/cli.rs`: every long option string that `main.rs` matches (`"--name"`)
   is in `man/psh.1`, so a new option without docs fails. Read both files with `include_str!`. Red first: run it before
   you write the OPTIONS section.
5. **Checklist.** Fill the Proof cells of the M7 rows "`psh-full` and static `-full` builds" (the `nix build` commands)
   and "Man page" (the test, and `man -l man/psh.1` renders with no warning: `groff -man -ww -z man/psh.1` from the dev
   shell's `nix shell nixpkgs#groff` if groff is not in it).

Not in P1 (YAGNI): tarballs, deb, rpm, AUR (P2); completions files; a `--help` option; a man page generator; a second man
page for `config.lua` (the README and decisions cover it for v1).

Budget: about 40 lines of Nix and 25 test lines. The man page is docs and has no line budget beyond the size above.

## Your role: one worker on dev-02

One worker, in the `tdm` space `full-man` on dev-02, branch `full-man`. Start no other agents. Commit and push the branch
at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-full-man.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to an
earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main into
the branch. Scratch cleanup: quote paths (`rm -f -- "${d:?}"/x`), so no permission prompt stops you.

## Constraints

- No new crate, no flake input, no new feature flag. `flake.lock` and `Cargo.lock` do not change.
- No `pub` beyond `pub(crate)`. Use `#[expect]` with a reason, never `#[allow]`.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Put scratch folders in `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in this
  terminal.

## Done when

- The proof test was red, then green.
- On the branch, once: `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"`,
  then `nix build .#psh .#psh-full .#psh-static-x86_64-full .#psh-static-aarch64-full` pass, and
  `ls result*/share/man/man1/psh.1` lists the man page in each. The branch is pushed.
- `groff -man -ww -z man/psh.1` gives no warning.
- The report gives the red and green result, the nix build lines, the man page size, and the net Nix and test lines.
