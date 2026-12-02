# 0109: example configs and `psh --init-config` (E1)

## Goal

A new user has no config and no example to edit. Ship good, commented example configs, install them with every
package, and let `psh --init-config` write the starter files into place. The user chose this design on 2026-12-02.

## Design

1. **Decision.** Add a section "Starter files" to spec/decisions/0003 (startup files), commit it alone first:
   `--init-config` writes the starter `config.lua` and `~/.pshrc` from the examples embedded in the binary, and never
   overwrites a file that exists; an interactive start with neither file prints one hint line; script, `--agent`,
   `--pure` and restricted mode never print it and never write.
2. **`examples/`** (repo root; one source for the binary and the packages), each file real and commented in the public
   docs tone (short, friendly, says what to uncomment):
   - `config.lua`: the starter: a prompt or theme line, the editor keys, two abbreviations, one hook, a table theme, and
     commented lines that point at `config-batteries.lua`;
   - `config-batteries.lua`: `psh.use` for starship, zoxide, fzf, atuin and direnv, and one `psh.plugin` line;
   - `pshrc`: `PATH`, aliases, a function, and the interactive guard (`[[ $- == *i* ]] || return`), as 0003 shows;
   - `restricted.toml`: one profile (a backup user that may run `rsync` with any arguments, Landlock on), in the format of
     0041, as an admin example for `/etc/pumice/restricted.d`;
   - `plugin/plugin.lua` and one command file: a minimal plugin (0015 layout).
   Every Lua call and policy key must exist (read prelude.lua, the policy code, 0015, 0041). No invented API.
3. **`psh --init-config`** (`main.rs`, next to the other options; it must be in `man/psh.1`, the test enforces it):
   writes `$XDG_CONFIG_HOME/pumice/config.lua` (default `~/.config`, folders made) and `~/.pshrc` from `include_str!` of
   `examples/config.lua` and `examples/pshrc`. For each: written, or kept because it exists. One line per file on
   standard output, exit 0; exit 1 when a write fails. No other option combines with it.
4. **Hint.** An interactive, non-restricted, non-pure start where neither `config.lua` nor `~/.pshrc` exists writes once,
   to standard error, before the first prompt: `psh: no config yet; psh --init-config writes a commented starter`.
   Reuse the place in script.rs `startup` that already looks for both files; no second lookup.
5. **Install.** Each package puts `examples/` under `share/pumice/examples/`: the Nix packages (`postInstall`; add
   `/examples/` to the source filter), nfpm (`/usr/share/pumice/examples/`), both PKGBUILDs, and the tarball (an
   `examples/` folder). The man page FILES section and the README "Quick start" name the command and the path, in one
   or two lines each.
6. **Tests** (red first; table rows in the existing files and helpers):
   - cli.rs: `--init-config` in a scratch HOME writes both files with the example text; run twice, the second run keeps
     both and does not change them; a failing write (read-only folder) gives exit 1;
   - the hint: shown for an interactive start with no files (pty helper), not shown with a file present, not shown in
     script mode, `--pure` or `--agent`;
   - the examples stay valid: an interactive psh loads `examples/config.lua` and `config-batteries.lua` with no Lua
     error (the `psh.use` integrations whose programs are missing must not error: check how `psh.use` behaves first),
     `examples/pshrc` runs in script mode and in interactive mode, `examples/restricted.toml` loads in the policy parser
     (the debug `PSH_TEST_POLICY_ROOT`, 0041), and the plugin loads from a local path.

Not in E1 (YAGNI): more than one starter, an interactive wizard, `--init-config` options (force, a target folder), a
starter for `~/.profile`, updating files that exist, a hint setting.

Budget: about 60 Rust source lines, 80 test lines; the example files are docs (aim for about 150 lines in total).

## Your role: one worker on dev-02

One worker, in the `tdm` space `example-configs` on dev-02, branch `example-configs`. Start no other agents. Commit and
push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-example-configs.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix
to an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main into
the branch. Make file edits with the Edit or Write tool, not shell heredocs, and quote paths in `rm`
(`rm -f -- "${d:?}"/x`), so no permission prompt stops you.

## Constraints

- No new crate, no flake input, no feature flag. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`.
- Comments say why, never a decision number (`make comments` checks it).
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, `.config/` or `.github/`. The
  Makefile: only the tarball part of `release`.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Scratch folders through `mktemp -d`.
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- Each test row was red, then green.
- On the branch, once: `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"`
  and `nix build .#psh .#psh-full` pass; `ls result*/share/pumice/examples` lists the files; `make release` puts
  `examples/` in each tarball and in the deb and rpm (`dpkg-deb -c`, `rpm -qlp`). The branch is pushed.
- The report gives the red and green rows, the example files with their line counts, and the net source and test lines.
