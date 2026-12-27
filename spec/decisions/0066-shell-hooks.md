# 0066: the prompt hooks of bash and zsh

Status: accepted, 2026-12-27.

## Context

Tools print lines for bash and zsh that install a hook: `eval "$(zoxide init bash)"`, `eval "$(direnv hook zsh)"`. psh loaded them with no
error and never ran the hook. `psh.use` is the way for the tools that psh knows; this is for the others, and for a line from a README.

Compared with bash 5.3 and zsh 5.9 in a terminal:

| Case | bash | zsh |
|---|---|---|
| `$?` in each hook | The one of the last command | The same |
| `$?` of the next command | The one of the last command | The same |
| Order | The items of `PROMPT_COMMAND` | The function, then its array; a name with no function is passed over |
| `chpwd` in `( )` or `$( )`, and for the same folder | - | Runs |
| A syntax error or `set -u` error in a hook | A message; the next hook runs | A message |
| Ctrl-C in `preexec` | - | The command does not run |

## Decision

- `PROMPT_COMMAND` is a string, or an array whose items run in order. `precmd`, `preexec` and `chpwd` are functions, and `precmd_functions`,
  `preexec_functions` and `chpwd_functions` are arrays with the names of more.
- They run at the prompt of an interactive shell only. A script, `-c` (also with `-i`), `--agent`, `--repl`, a startup file, posix mode
  and restricted mode run none.
- Before each `PS1` prompt, not before `PS2`: the Lua event `prompt`, then `PROMPT_COMMAND`, then `precmd` and its array.
- Before a command: the Lua event `pre_exec`, then `preexec` and its array, with the line as typed in `$1`. zsh also gives a short and an
  expanded form in `$2` and `$3`. psh gives neither: its text would not be the one of zsh.
- After a change of the folder by `cd`, `pushd`, `popd` or `AUTO_CD`: the Lua event `cd`, then `chpwd` and its array. As in zsh, also in a
  subshell or command substitution of the prompt, and also when the folder is the same. A `cd` in a `chpwd` hook runs no
  hook, so it can not go on for ever; zsh runs them again.
- Each hook sees the `$?` of the last command, and so does the next command. No hook enters the history.
- An error ends that hook only, and the next one runs. `set -e` has no effect in a hook. `exit` ends the shell. Ctrl-C ends the hooks of that
  moment: the prompt comes, and a command that waits for `preexec` does not run. An item of `PROMPT_COMMAND` with a syntax error
  gives one message for each prompt.
- `timings` has a row for each hook, and a hook of more than 50 ms warns once (0045). The limit of 1 s of 0046 does not apply: a slow hook
  works in bash and zsh, and must work here.

An interactive shell removes `PROMPT_COMMAND` and the three arrays that it gets from its environment. A program that sets a variable must not
start code at the prompt. The init text of a tool also looks for its own name in `PROMPT_COMMAND`: with the value of a parent
bash, it would not install the hook. A script keeps the variables.

## Words that the init texts use

These also work in a script, where each one was an error before. `--posix` still refuses them.

| Word | At the prompt and in a script |
|---|---|
| `${a[(I)pattern]}`, `${a[(Ie)text]}` | The place of the last item that matches, from 1, or 0. An index of psh starts at 0, so this number is for a test, as in `(( ! ${a[(I)x]} ))` |
| `trap ... SIGINT`, `trap -p SIGINT` | A condition can start with `SIG`. The output has no `SIG`, as before |
| `setopt localoptions`, `setopt localtraps` | At the end of the function, its options, or the traps set after it, are as before. Outside a function: an error. A function that this one calls does not inherit it |
| `cd -q` | Changes the folder with no `chpwd`. In a script it is a plain `cd`, because no hook runs there |
| `[[ -o history ]]` | True at the prompt, false in a script, as in bash |

## Rejected

- To run what the environment has in `PROMPT_COMMAND`, as bash does: see above.
- `trap DEBUG`, `PS0`, `add-zsh-hook` and `zle` widgets: not part of this.

## Consequences

- With the output of zoxide 0.10 and direnv 2.38 for bash and for zsh, the folder is recorded, `z` goes to it, and an `.envrc` loads and
  unloads. A trap of `INT` that the user set stays in psh; in bash 5.3 the hook of direnv left `INT` ignored.
- The text of starship for bash draws its prompt at each command, with `\[` and `\]` visible and no duration (it needs `trap DEBUG`). Its text for zsh and both
  texts of atuin stop while they load. `psh.use` works for both.
- A hook that a user had in `~/.pshrc` with no effect now runs.
- `$(cd DIR && pwd)` at the prompt has the output of a `chpwd` that writes to standard output, as in zsh.
