# 0108: README rewrite

## Goal

The README grew one section per milestone and now feels scattered: a checkbox table, a note box that repeats the
feature list, six demos in a row before install, principles that repeat the demos. Rewrite it in the pattern that fish,
nushell and elvish share: what it is, show it, how to get it. The user approved this outline on 2026-12-02. Public
docs are lively and demo-driven, not spec prose: real commands with real output, short paragraphs, honest status.

## Outline (approved)

1. Banner, tagline (keep the current two lines), badges (keep; update the status badge text if it says pre-alpha and
   the roadmap says otherwise: it stays pre-alpha until v1).
2. Hero GIF: `docs/demo/interactive.gif` with its alt text.
3. **Highlights**: seven `###` sections. Each: one short paragraph, then 2 to 6 lines of code, with output where it helps
   (`# =>` lines or a fenced block), then its GIF where one exists.
   - *Your scripts just run*: POSIX first, the same result as dash, `--posix`. The conformance table (from the current
     "POSIX conformance") moves here. GIF: `works-today.gif`.
   - *Your habits come along*: `[[ ]]`, arrays, `${v//a/b}`, a zsh glob with qualifiers, bash-completion unchanged. GIF:
     `habits.gif`.
   - *Set up out of the box*: highlighting, autosuggestions, Tab menus with descriptions, emacs and vi keys, job control,
     shared history. GIF: `configured.gif`.
   - *Config in Lua*: a short `config.lua` (prompt, abbreviation, hook, a plugin, a table theme), plugins as plain Lua in
     git with a lock file, never a binary from a download.
   - *Data when you want it*: `|` stays a byte pipe; `|>` gives tables, data commands, `sql`, `to md`, Lua data commands.
     GIF: `data.gif`. Say that it is in the `-full` build.
   - *Safe for agents and servers*: `--agent` (JSON errors, timeouts, output caps), restricted profiles with Landlock,
     seccomp and namespaces, `psh --ctl`. GIF: `locked-down.gif`.
   - *Fast*: first prompt with a plugin-heavy config, from `bench/baseline.json` and the last M6 bench line in
     docs/progress.md (psh about 4 ms, zsh about 124 ms); say how it is measured (`make bench`).
4. **Install**: Nix (`nix run`/`nix build`, `#psh-full`, static builds), home-manager and NixOS module snippets (from
   `nix/hm-module.nix` and `nix/nixos-module.nix`), cargo (`-p psh --features data`), and "with the first release":
   tarball, AUR `pumice-bin` and `pumice`, deb, rpm (`make release` makes them; there is no release yet: say so).
   Distro packages name the binary `pumice` with a `psh` link (the Perl Shell). How to make it the login shell
   (`/etc/shells`, `chsh`, or `users.users.<name>.shell` on NixOS).
5. **Quick start**: the three files table (`~/.profile`, `~/.pshrc`, `config.lua`) and that scripts never read the
   interactive config.
6. **Documentation**: `man psh`, the decision records, the roadmap and the v1 checklist. One line that a book (mdBook in
   `docs/book/`) comes next; no link to it yet.
7. **Status**: one short table M1 to M7 (M7 in progress), and that v1 comes after a one-week daily-driver trial.
8. **Contributing** (keep, shorten) and **License** (keep).

Remove: the checkbox comparison table, the pre-alpha note box, "Works today", "Principles" (their points go into the
highlights). Delete `docs/assets/yes.svg` and `no.svg` if nothing else uses them (`rg`).

## Facts

Every command shown with output must be real: run it with the `psh-full` build of this branch (`nix build .#psh-full`)
in a scratch `HOME` (`mktemp -d`), and paste the real output. Every option, Lua function and module option must exist
(read `man/psh.1`, `crates/psh/src/prelude.lua` or the Lua code, and the modules). No claim without a test, a bench or
a demo behind it; numbers come from the repo, not from memory. Keep it short: aim for about the length of the current
README (184 lines) or less.

## Your role: one worker on dev-01

One worker, in the `tdm` space `readme-rewrite` on dev-01, branch `readme-rewrite`. Start no other agents. Commit
(`docs(readme): ...`) and push the branch; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-readme-rewrite.md`, then stop. Make file edits with the Edit or Write tool, not shell heredocs, and
quote paths in `rm` (`rm -f -- "${d:?}"/x`).

## Constraints

- README.md and the two svg files only. No code, no other docs.
- Never print the environment or a secret, also not in a sample output (scratch `HOME`, no real user names or paths in
  shown output).
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- `make quick` passes and the branch is pushed.
- The report lists each command shown with output and where it was run, the line count, and what was removed.
