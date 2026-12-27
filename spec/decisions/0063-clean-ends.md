# 0063: a failed fork, no memory and a file over the limit

Status: accepted, 2026-12-26.

## Context

The system can refuse a process, memory or a file size. psh went on after a failed `fork`, so `while :; do sleep 30 & done` ran for ever at
the limit, with one error line for each round. A failed allocation aborted with a text of Rust and a core file. A built-in that wrote past
`ulimit -f` ended the shell by SIGXFSZ, also with a core file.

bash 5.3 in a scope of 14 tasks, with 40 background jobs:

| Case | bash 5.3 |
|---|---|
| A script | Tries again for about 15 s, with a line each time, then `fork: Resource temporarily unavailable` and status 254 |
| `EXIT` trap | Runs, with 254 in `$?` |
| In a function, before `\|\|`, in the condition of `if`, with `set -e` | The shell ends all the same |
| In a subshell | The subshell ends with 254 after its own `EXIT` trap, and the parent goes on |
| No memory (`ulimit -v`) | `xrealloc: cannot allocate N bytes`, status 2 |
| A built-in past `ulimit -f` | Ends by SIGXFSZ (153) with a core file; with a trap for it, an error and status 1 |
| A program that SIGXFSZ or SIGXCPU ended | A line with the text of the signal, for a foreground job; none for a stage before the last one |

## Decision

A failed fork (`EAGAIN`, `ENOMEM`), of each kind of command:

- psh tries again 10 times, after 1, 2, 4 ... 512 ms. A caught signal costs no try. Ctrl-C ends the wait, and so does the end of the time of
  a hook. Where a second process waits for the program (`--timeout`, `--cmd-timeout`, `--max-output`, `--trace`), SIGINT, SIGTERM, SIGHUP and
  SIGQUIT are blocked during the tries, so Ctrl-C and SIGTERM can take up to 1 s there.
- Before each new try it reaps its children that ended, because they count as processes until then. `wait` still gets their statuses. A later
  command of a pipeline with job control reaps none: the first one can have ended, and its reaping would remove the group to join.
- Then it writes one line, `fork: ` with the text of libc (`Resource temporarily unavailable`, `Cannot allocate memory`), and ends as after
  another fatal error, with status 254: the `EXIT` trap runs. No `||`, `if` or `command` goes on after it. At the prompt, in a startup file and with `--repl`, only that input ends.
- A pipeline first waits for the commands that did start, as after a failed pipe. With none, there is no job and no wait. No signal goes to a
  group 0 or 1, which for `kill()` are the shell itself and every process.
- An async segment gets one line, and the prompt comes after one wait. A completion then has no candidates, and no line.
- The JSON line has the status 254.

No memory:

- `psh: out of memory` and status 2. With `--json-errors` it is a line of the kind `limit`. No `EXIT` trap runs, because it could need memory.
  The terminal gets back the mode that the editor changed. A child ends alone, and its parent goes on.
- The hook of the standard library for this is not stable. So psh has an allocator of its own, which calls the one of the system and looks at
  the result. It is in `sys`, the one module that may have `unsafe` (0006).
- A read of a file, of `$( )` or of the input of a data command that is too large for the memory is an error of that command, and so is the
  width of `printf`: that code asks for memory that may be refused.

SIGXFSZ and SIGXCPU:

- psh ignores SIGXFSZ. A built-in past the limit gets `File too large` and status 1, and the shell goes on. It is as with a full disk: a loop
  of `echo` past the limit writes a line each time and does not end by itself.
- A program gets the action that psh had at its start: `exec` sets it just before the call, and so do Lua (`os.execute`, `io.popen`)
  and `complete --from-help`. After `trap '' XFSZ` programs ignore the signal too.
- A program that SIGXFSZ or SIGXCPU ended has a line: `psh: line 1: head -c 9999 /dev/zero >f: File size limit exceeded`. As in bash, it has
  the source text, not the expanded words, which can be secrets, and is for the foreground and for the last command of a pipeline. It has no
  process ID and no note about a core file.

## Consequences

- A script that went on after a failed fork with status 2 now ends with 254.
- One wait for a process can take 1 s, also at the prompt.
- With `--cmd-timeout`, `--max-output` or `--trace`, a second process waits for the program. When only its fork fails, that command has the status
  254 and the script goes on.
- After a failed fork, a new process can get the ID of a child that was reaped and that no `wait` asked for. The ID then means the new process,
  and the status of the old one is lost.
- `kill -s XFSZ $$` no longer ends psh.
- Each allocation has one more test for null.
- A limit of the kernel for memory (a cgroup) still kills psh with no message: no allocation fails there.
- Other signals have no message.
