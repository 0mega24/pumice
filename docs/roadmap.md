# Roadmap

v1 is done when the four checks in spec/decisions/0019 pass. bd holds the live task list (`bd ready`).
Each milestone ends with its exit check, run by the orchestrator.

| Milestone | Scope | Decisions | Exit check |
|---|---|---|---|
| M1 POSIX core | `psh-syntax`: lossless lexer, parser, syntax tree. `psh`: expansions, executor, redirections, pipelines, POSIX builtins, `set` options, traps. | 0008 | 100% on the POSIX suite set. |
| M2 Interactive base | Job control and signals. `psh-editor`: raw mode, rendering, keymaps, history file, highlighting, autosuggestions, terminal protocols, transient prompt, async segments. | 0009, 0011 | Checklist lines for M2 pass; start and redraw budgets met (0017). |
| M3 Config and extension | Startup files and the guard, the Lua API, completion specs, abbreviations, plugin manager and lock file, built-in integrations. | 0003, 0010, 0015, 0016 | Checklist lines for M3 pass; the user's `.zshrc` ports with no missing feature. |
| M4 Extensions | L2 bash and L3 zsh features, compat corpus. | 0008, 0019 | L2 suite pass, L3 tests pass, compat corpus works. |
| M5 Agent and restricted | `--agent` with JSON errors, trace and limits. Restricted profiles with all layers. | 0002, 0012, 0013 | Checklist lines for M5 pass, including a refusal test for each rule. |
| M6 IPC and data | Control socket and `psh ctl`. `\|>` pipeline and SQL (feature `data`). | 0004, 0014 | Checklist lines for M6 pass; minimal build has no SQL crates. |
| M7 Packaging | `psh-full`, tarballs, AUR, deb, rpm, home-manager and NixOS modules, man page. Then the one-week login shell trial. | 0005, 0018, 0019 | All four checks in 0019 pass. |
