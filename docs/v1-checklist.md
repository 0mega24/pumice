# v1 checklist

Each line is one feature. "Proof" names the test that shows it works. A line is done only when that test
exists and passes. Workers replace `-` with the test path.

| M | Feature | Proof |
|---|---|---|
| M1 | Lossless lexer: tokens give back the exact input; incomplete input does not fail | `crates/psh-syntax/tests/corpus.rs`, `crates/psh-syntax/tests/syntax/tokens.rs` |
| M1 | Parser for all of XCU 2.10 grammar, errors with line and column | `crates/psh-syntax/tests/syntax/` (`errors.rs` for line and column) |
| M1 | Quoting: backslash, single, double, `$'..'` (XCU 2.2) | `tests/posix/2.2/` (`dollar-single-*` for `$'..'`) |
| M1 | Parameter expansion, all XCU 2.6.2 forms | `tests/posix/2.6.2/`, `crates/psh/src/pattern/tests.rs` |
| M1 | Command substitution `$(..)` and backquotes | `tests/posix/2.6.3/`, `tests/posix/2.7/` (redirection targets, here-documents) |
| M1 | Arithmetic expansion `$(( ))` with checked arithmetic | `tests/posix/2.6.4/`, `crates/psh/src/arith/tests.rs` |
| M1 | Tilde expansion, field splitting with `IFS`, pathname expansion, quote removal | tilde: `tests/posix/2.6.1/`, `crates/psh/tests/exec.rs`; field splitting: `tests/posix/2.6.5/`, `tests/posix/2.5/`, `crates/psh/src/field/tests.rs`; pathname expansion: `tests/posix/2.6.6/`, `tests/posix/2.13/`, `crates/psh/src/glob/tests.rs`; quote removal: `tests/posix/2.6.7/` |
| M1 | Simple commands, pipelines, `&&`/`\|\|`, lists, `&`, subshells, groups | `tests/posix/2.9.1/`-`2.9.4/`, `tests/posix/2.14/`, `crates/psh/tests/exec.rs` |
| M1 | `if`, `while`, `until`, `for`, `case` (with `;&`), functions | `tests/posix/2.9.4/`, `tests/posix/2.9.5/`, `tests/posix/2.9.1/function-*`, `tests/posix/2.14/` (`break-*`, `continue-*`, `unset-function*`) |
| M1 | Redirections: `<`, `>`, `>>`, `>\|`, `<>`, `<&`, `>&`, here documents | `tests/posix/2.7/`, `crates/psh/tests/redirect.rs` |
| M1 | All POSIX special builtins and the shell builtins of XCU chapter 3 | `tests/posix/2.14/`, `tests/posix/<builtin>/` (`alias`, `cd`, `command`, `echo`, `false`, `getopts`, `hash`, `kill`, `printf`, `pwd`, `read`, `test`, `times`, `trap`, `true`, `type`, `ulimit`, `umask`, `unalias`, `wait`); the `set` option effects: `tests/posix/set/` |
| M1 | `set` options: `-e`, `-u`, `-x`, `-f`, `-n`, `-v`, `-C`, `-a`, `-b`, `-m`, `-o pipefail` | `tests/posix/set/` (`errexit-*`, `xtrace*`, `verbose*`, `noexec*`, `pipefail`, `option-table`) |
| M1 | `trap` and signal handling for scripts | `tests/posix/trap/`, `tests/posix/2.11/`, `tests/posix/2.12/traps-in-subshell`; `crates/psh/tests/exec.rs` `sigpipe_ignored_at_entry_stays_ignored` |
| M1 | Exit status rules of XCU 2.8.2 | `tests/posix/2.8/` (`not-found*`, `not-executable*`, `signal-status`, `pipeline-last`); `return-above-255` is in `skip.txt` |
| M2 | Job control: process groups, `fg`, `bg`, `jobs`, `wait`, Ctrl-Z, Ctrl-C | `crates/psh/tests/interactive.rs` `rows`: the job control rows (Ctrl-Z, `jobs`, `bg`, `fg`, Ctrl-C, reports, `set -b`, `exit` warning); smoosh `sh.monitor.bg`, `sh.monitor.fg`, `builtin.jobs`, `builtin.kill.jobs`; yash `sig*-p.tst` (the signal matrix of `signal_action_test`: the `-i`/`-m` files, 3 to 8), `fg-p`, `bg-p`, `job-p`, `kill4-p` |
| M2 | Raw mode is restored on exit, on suspend and before each command | `crates/psh/tests/interactive.rs` `rows`: on exit `Pty::finish` checks the mode, before each command the `stty -a` row, on suspend the `stty -icanon; kill -TSTP` row |
| M2 | emacs and vi keymaps with named actions | emacs part: `crates/psh/tests/interactive.rs` `rows` (Ctrl-B/F, Alt-B/F, Ctrl-K/U/W/Y/T/H, Alt-D, Alt-Backspace, Ctrl-L), `a_lone_escape_does_not_take_the_next_key`; vi: `interactive.rs` `vi_rows` (ESC, h l w b 0 $, x, counts, dw, cw, i a A I, u, p, k j, `/`, r, ~, `.`, n N, v, Backspace, cw with a count, `set -o emacs`) |
| M2 | Multi-line edit, wide characters, resize | `crates/psh/tests/interactive.rs` `rows` (a two-line command recalled, Up and Down inside it, a wide character), `a_long_line_wraps_and_a_resize_draws_it_again`; `crates/psh-editor/src/screen.rs` `a_key_press_on_a_long_buffer_redraws_within_the_budget` (0017) |
| M2 | Syntax highlighting from `psh-syntax`; unknown commands marked | `crates/psh/tests/interactive.rs` `highlight_suggestion_and_completion` (unknown and known command, keyword, quote, variable); `crates/psh/src/assist.rs` `highlighting_a_long_buffer_stays_within_the_budget` (0017) |
| M2 | Autosuggestions from history and completions | `crates/psh/tests/interactive.rs` `highlight_suggestion_and_completion` (suggestion with Right and Alt-F; Tab for a command, a folder, a file, a variable, the common prefix and the list) |
| M2 | History file with metadata, shared between sessions, `ignore_dups`, `ignore_space` | `crates/psh/tests/interactive.rs`: `history_is_shared_and_private`, `history_skips_bad_lines_and_keeps_the_newest`, `history_does_not_follow_a_symlink`, `rows` (Up, Down, Ctrl-R, `fc`, `!` in `PS1`, ignored lines; Up and Down on typed text visit only the lines that hold it) |
| M2 | `~/.profile` (login), `ENV`, `~/.pshrc` with its guard, `--pure`, `is-interactive` | `crates/psh/tests/interactive.rs`: `pshrc_stops_at_the_guard_in_a_script_and_loads_whole_when_interactive` |
| M2 | `history import zsh\|bash\|fish` | `crates/psh/tests/cli.rs` `history_import_reads_old_files_and_adds_nothing_twice`, `history_import_rejects_a_bad_format_and_a_missing_file`, `a_script_named_history_gets_its_operands` |
| M2 | kitty keyboard protocol, with fallback | `interactive.rs` `kitty_keys_decode_to_the_keys_of_the_tables` (query, push, pop, Ctrl and Alt keys, Esc); `rows` run with `TERM=dumb`: no query, legacy keys |
| M2 | OSC 133 and OSC 7 | `crates/psh/tests/interactive.rs` `the_terminal_gets_semantic_marks_and_the_folder`; the wait on one `poll`: `an_idle_prompt_does_not_wake_up`, `a_long_line_wraps_and_a_resize_draws_it_again` |
| M3 | Transient prompt | `crates/psh/tests/interactive.rs` `prompt_rows` (a two-line left and a right prompt become the transient one after Enter) |
| M3 | Async prompt segments | `crates/psh/tests/interactive.rs` `prompt_rows` (placeholder, then the text with no key typed; the typed line stays; a new prompt ends the old command; a command that closes its output; a `render` that fails or exits) |
| M3 | Startup files and modes as in the 0003 table; `--pure` | `crates/psh/tests/interactive.rs`: `config_lua_loads_only_in_an_interactive_shell` |
| M3 | `.pshrc` guard: top-level `return`, `is-interactive` | `crates/psh/tests/interactive.rs`: `pshrc_stops_at_the_guard_in_a_script_and_loads_whole_when_interactive` |
| M3 | Lua: prompt and theme | `crates/psh/tests/interactive.rs` `prompt_rows` (string, function with `$?`, list, right prompt and its drop, errors, `PS1` set later), `highlight_suggestion_and_completion` (`psh.theme`) |
| M3 | Lua: keybinds and editor options | `crates/psh/tests/interactive.rs` `LUA_ROWS`: the `psh.bind` rows (action name, function, program, F5, bad key and action), `psh.editor` rows |
| M3 | Lua: hooks (`startup`, `prompt`, `pre_exec`, `post_exec`, `cd`, `history_add`, `exit`, `not_found`) | `crates/psh/tests/interactive.rs` `LUA_ROWS`: the rows of each event, `history_add` giving `false`, a hook turned off after 3 failures, `psh.history` |
| M3 | Lua: commands, aliases, abbreviations, options, variables, `psh.run`, `psh.spawn` | `crates/psh/tests/interactive.rs`: `lua_rows`, `spawn_rows`, `spawn_ends_the_helpers` |
| M3 | Lua errors print file and line; the shell continues | `crates/psh/tests/interactive.rs`: `lua_rows` |
| M3 | Completion specs with all fish `complete` features; file fallback | `crates/psh/tests/interactive.rs` `completion_rows` (short, long and old flags, flag arguments, subcommands, argument lists, commands and functions, conditions, `files = false`, `wraps`, the fallback, quoting, errors, the shipped specs), `git_checkout_completes_the_branches` |
| M3 | Completion menu with descriptions | `crates/psh/tests/interactive.rs` `completion_rows` (fish style: one entry for the forms of a flag, typed part marked, description in parentheses, theme colors, columns, Tab, Shift-Tab, Enter, Esc, a typed key, pages), `kitty_keys_decode_to_the_keys_of_the_tables` (Shift-Tab) |
| M3 | Plugin manager: add, update, remove, list; lock file; lazy load | `crates/psh/tests/interactive.rs` `plugin_git_rows` (add, tag, update, remove, list, lock file, bad manifests), `plugin_rows` (folder path, lazy load by command, completion and event, `require`, errors); `tests/posix/ext/plugin.sh` (usage, bad lock files) |
| M3 | Integrations: starship, zoxide, fzf, direnv, atuin, mise, carapace, command-not-found | `crates/psh/tests/interactive.rs`: `integration_rows` (fake programs on `PATH`: starship arguments, right prompt, zoxide `add`/`z`/`zi`, fzf Ctrl-R/Ctrl-T/Alt-C and Esc, direnv set and unset, atuin `start`/`end`/Ctrl-R, last `psh.use` owns Ctrl-R, unknown name; mise at load, `cd` and `mise` commands with the old value put back; carapace matches, with a spec none, with no match the files; `pkgfile` and `nix-locate` hints), `a_fast_async_segment_skips_the_placeholder` (30 ms wait of the async segments), `integrations_do_nothing_without_their_program` |
| M3 | Self-documenting functions (`## name: text`) can be listed | `tests/posix/ext/doc.sh` |
| M4 | L2 bash features of 0008 | B1 (arrays, `local`, `declare`, `source`): `make l2` slice B1 (`tests/l2/must-pass.txt`, reasons in `tests/l2/skip.txt`); `tests/posix/ext/` `array`, `array-posix` (off in posix mode), `assoc`, `declare`, `local`, `source`. B2 (tests and arithmetic): `make l2` slice B2; `tests/posix/ext/` `arith`, `arith-data`, `arith-posix` and `paren-posix` (off in posix mode: `((` is a nested subshell), `dparen`, `dbracket`, `dbracket-test`, `regex`. B3 (expansions, here-strings, process substitution, `function`): `make l2` slice B3; `tests/posix/ext/` `brace`, `brace-limit`, `param-ops`, `here-string`, `process-sub`, `function`, `expand-posix` (off in posix mode). |
| M4 | L2 bash features of 0008 | K1 (`complete`, `compgen`, `compopt` and their part of the menu): `make l2` file `builtin-completion` (`tests/l2/must-pass.txt`, reasons in `tests/l2/skip.txt`); `tests/posix/ext/` `compgen`, `complete-posix` (off in posix mode); `crates/psh/tests/interactive.rs` `completion_rows` (the rows from `complete` of bash), `nvm_completes_its_commands_versions_and_aliases` (the unmodified file of nvm). |
| M4 | L2 bash features of 0008 | K3a (`extglob`, 0036): `make l2` files `extglob-match` and `extglob-files` (`tests/l2/must-pass.txt`, reasons in `tests/l2/skip.txt`); `tests/posix/ext/` `extglob` (off and on, quoted groups, the `!(` rules, `compgen -X`), `extglob-posix` (off in posix mode); `crates/psh/src/pattern/tests.rs` (`extended_cases`, `nested_groups_are_bounded`), `crates/psh/src/glob/tests.rs`. |
| M4 | L2 bash features of 0008 | K3b (`;;&`, `FUNCNAME`, `BASH_SOURCE`, `printf -v` and `%q`, the `shopt` names, `failglob`, `nocasematch`, 0037): `tests/posix/ext/` `case-continue`, `call-stack`, `printf-v`, `shopt-names`; `crates/psh-syntax/tests/syntax/compound.rs`; `crates/psh/tests/exec.rs` `statuses_and_messages` (`-c`, the fixed names, posix mode). `lastpipe` and `shopt -o` (0037): `tests/posix/ext/` `lastpipe`, `lastpipe-posix` (off in posix mode), `shopt-o`; `make compat` case `bash-completion/command` (`complete -C` of a wrapped command). |
| M4 | L3 zsh features of 0008 | Z2 (setopt, parameter flags, print, AUTO_CD): `tests/l3/param/`, `tests/l3/print/`, `tests/l3/setopt/`, `tests/posix/ext/zsh-posix`, `crates/psh/tests/interactive.rs` AUTO_CD row |
| M4 | L3 zsh features of 0008 | Z3 (directory stack, `~N`, `hash -d`): `make l3` cases `tests/l3/dirs/` (recorded from zsh); `make l2` file `builtin-dirs` (`tests/l2/must-pass.txt`); `tests/posix/ext/dirstack-posix` (off in posix mode); `crates/psh/src/builtin/dirstack/tests.rs` |
| M4 | L3 zsh features of 0008 | Z1 (`**/`, glob qualifiers, `shopt` glob options): `make l3` cases `tests/l3/glob/` (recorded from zsh); `make l2` files `glob-bash` and `globstar` (`tests/l2/must-pass.txt`, reasons in `tests/l2/skip.txt`); `tests/posix/ext/` `shopt`, `glob-posix` (off in posix mode); `crates/psh/src/glob/tests.rs`. |
| M4 | L3 zsh features of 0008 | Float arithmetic, `EPOCHSECONDS`, `EPOCHREALTIME` and `printf` floats (0039): `make l3` cases `tests/l3/arith/` (recorded from zsh; `timer` is the `timer` function of a daily `.zshrc`); `tests/posix/ext/` `printf-float`, `epoch` (recorded from bash), `float-posix`; `crates/psh/src/arith/tests.rs` `float_values_and_their_text` |
| M4 | Compat corpus: nvm.sh, bash-completion, asdf, sdkman, conda hook | `make compat` (`tests/compat/`, recorded from bash, in `crates/psh/tests/posix.rs`): nvm, asdf, sdkman, conda; `nvm_completes_its_commands_versions_and_aliases` (the unmodified file of nvm). K3c, bash-completion 2.16 unmodified: `make compat` cases `tests/compat/bash-completion/` (`load`, `specs`, `cd`, `ls`, `grep`); `crates/psh/tests/interactive.rs` `completion_rows` (`ls --col`); `tests/posix/ext/` `eval-dashes`, `eval-posix`, `declare-functions`, `type-words`, `mapfile`, `mapfile-unsupported`, `bind`, `builtins-posix`, `unset-outer`, `unset-outer-posix` (0038). |
| M5 | `--agent` defaults, JSON errors, trace | A1: defaults and JSON errors; trace in A2. `crates/psh/tests/cli.rs`: `json_error_lines` (parse, exec and status lines, `set +e`), `invocation` (the three options of `set`, `-i` and a terminal refused), `startup_variables` (no `.pshrc`) |
| M5 | Limits: run timeout, command timeout, output cap, rlimits | - |
| M5 | `--clean-env` and `--env` | `crates/psh/tests/cli.rs`: `startup_variables` (the four kept names, `--env` set and not set), `invocation` (`--env` without `--clean-env` or without a name) |
| M5 | Restricted: policy file ownership checks | - |
| M5 | Restricted: profile selection order | - |
| M5 | Restricted: each forbidden action is refused | - |
| M5 | Restricted: `SSH_ORIGINAL_COMMAND` checked as plain words | - |
| M5 | Restricted: Landlock, seccomp, network and private tmp layers | - |
| M5 | Restricted: syslog of each command | - |
| M6 | IPC socket: permissions and `SO_PEERCRED` refusal of other uids | - |
| M6 | `psh ctl` reload, set, event, query; changes apply at the prompt | - |
| M6 | `\|>` pipeline, data commands, table output, JSON lines to pipes and files | - |
| M6 | `sql` with SQLite; minimal build gives a clear error for `\|>` | - |
| M6 | `--posix` turns off `\|>`, L2 and L3 | - |
| M7 | `psh-full` and static `-full` builds | - |
| M7 | Release tarballs, AUR, deb, rpm | - |
| M7 | home-manager and NixOS modules | - |
| M7 | Man page | - |
| M7 | Budgets of 0017 met | - |
