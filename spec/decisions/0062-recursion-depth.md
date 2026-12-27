# 0062: recursion that does not end is an error

Status: accepted, 2026-12-26.

## Context

A function that calls itself without end, or `eval`, `.`, a trap, an alias or a script that does the same, used the whole
stack. The shell ended with SIGSEGV: no message, no `EXIT` trap, and an interactive session was lost.

What others do:

| Shell | `f() { f; }; f` | After the error |
|---|---|---|
| POSIX | says nothing | |
| dash | crashes | |
| bash | crashes, unless `FUNCNEST` is set | drops the line, a script goes on with the next one |
| zsh | `maximum nested function level reached` | the script ends with status 1 |

## Decision

- Each new level of shell code compares the stack address with the end of the stack and a reserve: a command, an expansion,
  arithmetic, a subscript, a brace list, a pattern group. There is no fixed number of levels: the depth depends on
  `ulimit -s`, also when the script changes it. An unlimited stack counts as 1 GiB.
- The parser has the same check, next to its limit of 200 levels. A nested `$((` counts as a level, so 201 of them are now a
  syntax error; 400 worked before.
- The error is `NAME: recursion too deep`, with its line, and a JSON line under `--agent`. The status is 1. NAME is the
  function that runs, else the word that names the command, else the shell. The command of a sourced file has its own word,
  such as `.`, also when a function sourced it.
- **A check that finds no stack sets one flag**, whatever the code around it makes of the failure. The command that ends turns
  the flag into the one error, and no other message is written before it. So `n=$((n+1))`, `let` and `[` near the end give the
  same error as a call. While the flag is set, no substitution starts and no text runs, also not in a child.
- An error of a fixed limit, such as 200 levels of the parser, keeps its own message and status.
- **A script ends**, as in zsh. The `EXIT` trap runs and the redirections are undone. An interactive shell drops the line
  and gives the next prompt.
- `FUNCNEST=N` limits the function calls, as in bash. Unset, 0 or no number is no limit. The error is the same one, with
  `(FUNCNEST=N)`.
- No code runs between the error and the end of the script or line: not the `always` block of zsh, not the rest of a file
  of `.`, not the code after `compgen -F`. Only the `EXIT` trap runs, once.

## Why a script ends

- The other errors that stop the code in the middle of a command, such as a bad expansion, end a script in psh. The code
  after the error would run with half of the work of the function done.
- zsh does the same. POSIX gives no rule.

bash was the other option: with `FUNCNEST` it leaves all levels at once, drops the line of the script and runs the next one.
It also takes one step for each level, so speed is no reason against it.

## Why no level goes on

In `f() { { f; } always { f; }; }`, a level that goes on after the error goes down again. Each level does this, so the script
takes 2^depth steps: with some thousand levels it never ends, and it writes an error at each step. So the error ends all
levels at once, for each construct that runs code after a failure.

## Limits

- A child process has only its status to give. `f() { (f); f; }` and `x=$(f); f` still take 2^depth steps, in processes. A
  redirection with no command (`>o$((1))`) runs in a child too: it writes the error, and the script goes on with status 1.
- Lua stops at 200 nested calls with an error of its own. A Lua command that calls itself twice through `psh.run` still
  takes 2^depth steps; Ctrl-C ends it.
- The kernel keeps room for the stack when the shell starts. A script that raises its own limit gets at most 120 MiB, about
  48,000 levels.
- JSON has a fixed limit of 128 levels and no check. On a stack under 120 KiB, JSON that deep can still crash its stage of a
  `|>` pipeline.
- A limit that another process sets with `prlimit` while the shell runs is not seen.
