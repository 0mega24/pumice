# 0101: table themes by name, from config and plugins (Themes T4)

bd: psh-pv2.5 (epic psh-pv2)

## Goal

The last part of the table themes epic. A table theme gets a name, so a plugin can ship one and a user picks it with one
line. T2 gave `psh.table { ... }` (border, index, header_rule, padding) and the cell styles (0052). T3 gave formatters,
the `table` command and `to md`.

```lua
-- in a plugin (or config.lua)
psh.table.theme("dracula", {
  border = "heavy", padding = 1,
  styles = { table_border = "magenta", table_header = "bold green", table_number = "cyan" },
})
-- in config.lua
psh.plugin("github.com/someone/psh-table-dracula")
psh.table { theme = "dracula" }
```

```sh
table --themes          # lists the names: default, and the themes that config and plugins defined
```

Before you write code, add a section "Themes by name (T4)" to `spec/decisions/0052-table-themes.md` and commit it alone
(`docs(spec)`).

## Design (the decisions for 0052)

1. **`psh.table.theme(name, spec)`** defines a named theme: the keys of `psh.table { ... }` (border, index, header_rule,
   padding) and `styles`, a table of the table style names (`table_border`, `table_index`, `table_header`,
   `table_number`, `table_string`, `table_bool`, `table_nested`) with style text in the form `psh.theme` takes. Wrong
   keys or values are errors with their place, as `psh.table` gives. A later definition with the same name replaces it.
   The name `default` is the README mockup and can not be redefined.
2. **`psh.table { theme = "name" }`** applies the named theme: its options and styles, then the other keys of the same
   call on top. An unknown name is an error with its place. Styles that the theme sets go through the same path as
   `psh.theme`, so `NO_COLOR` still turns them off.
3. **Plugins** define themes with the same call, as they define commands (staged in a plugin load, as `psh.command` and
   `psh.data.command` are, so a failing plugin leaves no half theme). No new plugin API, no binary, no download in psh
   (0015).
4. **`table --themes`** writes the theme names, one per line, sorted, `default` first. It needs no input.
5. **Checklist.** Fill the themes line in `docs/v1-checklist.md`, and close the epic text there.

Not in T4 (YAGNI): theme files on disk, a theme registry or download, themes for the prompt or the editor, a preview
command.

## Red first

Rows in the pty table with config (`data_on_a_terminal` or its neighbor) and `data_rows`: a theme defined and applied
(exact border and styled output); keys of the same call on top of the theme; an unknown name; a wrong key in a theme;
`default` can not be redefined; a plugin (a local path plugin in the test) that defines a theme, and a plugin that fails
after its theme call leaves no theme; `table --themes`.

## Budget

About 120 source lines and 120 test lines, net.

## Files to read

AGENTS.md, docs/review.md (steps 6 to 8: the git rules), spec/decisions/0006, 0007, 0010, 0015, 0051, 0052;
`crates/psh/src/prelude.lua` (`psh.table`, staging), `crates/psh/src/loader.lua`, `crates/psh/src/lua.rs`,
`crates/psh/src/data.rs` (the table options and `table` command), `crates/psh/tests/data.rs`.

## Your role: one worker on dev-01

One worker, in the `tdm` space `table-named` on dev-01, branch `table-named`. Start no other agents. Commit and push the
branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-table-named.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to an
earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main into
the branch.

## Constraints

- Change POSIX behavior on purpose only with a decision record (AGENTS.md). If a fix needs one, or bash and POSIX
  disagree, stop and ask the user.
- No new crate, no flake input, no new feature flag. No `pub` beyond `pub(crate)`. Use `#[expect]` with a reason, never
  `#[allow]`. Search for an existing function before you write one (`rg`).
- Other workers run on other branches at the same time. Touch only the files that your beads need. Do not reformat or
  rename code outside them.
- Mutants: zero missed in the critical modules that the diff touches (`.cargo/mutants.toml`).
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Put scratch folders in `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- If you go over the budget, stop and ask the user with the numbers. The user accepts up to +20% for fixes that a review
  finds. If a check fails twice, stop and ask the user in this terminal.

## Done when

- Each design point has its rows, red first.
- On the branch, once: `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"`
  and `nix build .#psh` pass, and the branch is pushed.
- `make posix`, `make l2`, `make l3` and `make compat` run once at the end. Counts are the same as base or higher, and
  the report gives both.
- The report gives, the red and green rows. It also gives the net source and test
  lines.
