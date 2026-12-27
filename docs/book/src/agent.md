# Agent mode

`psh --agent` is for programs that drive a shell: a coding agent, a CI step, a tool that runs a script and reads
the result. It is script mode with strict defaults, errors that a program can parse, a trace of every command, and
limits.

```console
$ psh --agent -c 'echo ok; false; echo unreachable'
ok
{"col":10,"command":"false","kind":"status","line":1,"message":"exit status 1","status":1,"type":"error"}
```

> [!WARNING]
> Agent mode is not a sandbox. For that, see [Restricted profiles](restricted.md).

## What changes

- **No startup file and no plugin.** `~/.pshrc` and `config.lua` are never read, so the same script gives the same
  result on every machine.
- **Strict by default.** `errexit`, `nounset` and `pipefail` are on. A script can turn one off with `set +e`.
- **Errors are JSON lines** on standard error (`--json-errors` is on).
- **A trace** of each command, with `--trace FILE` or `--trace-fd N`.
- **Limits**: 4096 processes and files of at most 64 GiB by default (`--limits`), and `--timeout`, `--cmd-timeout`,
  `--max-output` and `--rlimit`.

Plain `psh -c` keeps the POSIX defaults. Agent mode is opt-in.

## Try it by hand

`psh --agent --repl` reads one line at a time from standard input, with the prompt `agent> ` on a terminal, and
runs each complete input in one shell: variables, functions and `cd` carry over. After each input it writes
`[status N]` to standard error. A failure that ends an agent run ends only that input. Programs read `/dev/null`,
so they do not take your next lines. `--timeout` is refused; `--cmd-timeout` and `--max-output` work for each input.

## Errors

![psh --agent stops at the first failure and writes one JSON line for each error](img/features/agent-errors.gif)

A failed command stops the script (`errexit`), and one JSON object on standard error says where and why:

```console
$ psh --agent -c 'echo ok; ls /nope; echo unreachable'
ok
ls: cannot access '/nope': No such file or directory
{"col":10,"command":"ls /nope","kind":"status","line":1,"message":"exit status 2","status":2,"type":"error"}
```

The program printed its own message first; the JSON line follows it. The exit status of the shell is the status of the
failed command (2 here).

The keys are a contract:

| Key | Value |
|---|---|
| `type` | Always `"error"`. |
| `kind` | `parse`, `exec`, `status`, `timeout` or `limit`. |
| `line`, `col` | Where the command is in the script. Both are 0 for an error of the command line. |
| `command` | The text of the command, or `""` when there is none. |
| `status` | The exit status. It is 0 when it is not known at the report; the kind `status` has it. |
| `message` | Words for a person. Do not parse them; use `kind` and `status`. |

The other kinds look like this:

```console
$ psh --agent -c 'echo "open'
{"col":6,"command":"","kind":"parse","line":1,"message":"syntax error: unterminated double quote","status":2,"type":"error"}
$ psh --agent -c 'echo $nothing'
{"col":6,"command":"","kind":"exec","line":1,"message":"nothing: parameter not set","status":0,"type":"error"}
```

`kind` `limit` comes from `--limits`, `--max-output` or a shell that has no memory, and `timeout` from the two timeouts. A
restricted shell adds the kind `restricted`.

When the system has no room for a process, psh tries again for about 1 s. Then the script ends with status 254:

```json
{"col":1,"command":"","kind":"exec","line":1,"message":"fork: Resource temporarily unavailable","status":254,"type":"error"}
```

At the limit of `--limits` the kind is `limit`, and the message says which option changes it (see [Limits](#limits)).

## The trace

![psh --agent --trace writes JSON lines, and |> reads them](img/features/agent-trace.gif)

`--trace FILE` writes one JSON line for each command, as it ends. `--trace-fd N` writes to a descriptor that you
passed, so a parent can read it from a pipe. With a [restricted profile](restricted.md), `N` is 0, 1 or 2: the shell closes
each other descriptor, and `--trace FILE` is refused.

```console
$ psh --agent --trace t.jsonl -c 'cd /usr; echo hi; false || true'
hi
$ cat t.jsonl
{"argv":["cd","/usr"],"cwd":"/home/you/w","dur_ms":0,"start":1796242448080,"status":0,"type":"cmd"}
{"argv":["echo","hi"],"cwd":"/usr","dur_ms":0,"start":1796242448080,"status":0,"type":"cmd"}
{"argv":["false"],"cwd":"/usr","dur_ms":0,"start":1796242448080,"status":1,"type":"cmd"}
{"argv":["true"],"cwd":"/usr","dur_ms":0,"start":1796242448080,"status":0,"type":"cmd"}
```

| Key | Value |
|---|---|
| `type` | Always `"cmd"`. |
| `argv` | The words of the command after expansion. |
| `cwd` | The folder the command started in. `cd /usr` shows the old folder; the next line shows the new one. |
| `start` | Start time in Unix milliseconds. |
| `dur_ms` | How long it ran. |
| `status` | Its exit status. |

`false || true` is not an error: `||` handled the failure, so the script went on. A command that replaces the shell
(`exec`) or runs in the background has status 0 and `dur_ms` 0, because no process is left to wait for. On a pipe, a
line longer than `PIPE_BUF` can mix with a line of another process.

## Limits

![A run timeout, a command timeout and an output cap](img/features/agent-limits.gif)

| Option | Effect |
|---|---|
| `--timeout SECS` | Limit for the whole run. |
| `--cmd-timeout SECS` | Limit for each command that runs a program. |
| `--max-output BYTES` | Cut the output of each program after this many bytes. |
| `--limits pids=N,memory=SIZE,file_size=SIZE` | Limits of the session. `--limits off` turns the defaults off, not the limits of a parent. |
| `--rlimit cpu=N,as=N,nofile=N,data=N,fsize=N,nproc=N` | `setrlimit` for the shell and its children. |
| `--clean-env`, `--env NAME` | Keep only `PATH`, `HOME`, `LANG`, `TERM` and the names you list. |

A timeout sends `SIGTERM` to the process group, then `SIGKILL` after two seconds, and the status is 124 as for
`timeout(1)`. `--timeout` also ends the jobs that have a group of their own (`set -m`). A program that left with `setsid`
lives on, because it can be a server that other work uses, such as `sccache`. A command timeout gives two lines: the `timeout` and the `status` of the dead process.

```console
$ psh --agent --cmd-timeout 1 -c 'sleep 3'
{"col":1,"command":"sleep 3","kind":"timeout","line":1,"message":"timeout","status":124,"type":"error"}
{"col":1,"command":"sleep 3","kind":"status","line":1,"message":"exit status 124","status":124,"type":"error"}
```

### Processes, memory and file size

`--limits` stops a mistake, such as a fork bomb or a program that fills the disk, before it takes the machine down. The
error names the option:

```console
$ psh --agent -c 'while :; do sleep 60 & done'
{"col":13,"command":"","kind":"limit","line":1,"message":"limit: more than 4096 new processes of this user, so psh ends all that the session started; --limits pids=N changes it","status":254,"type":"error"}
$ psh --agent --limits file_size=1M -c 'head -c 2M /dev/zero >big'
{"col":1,"command":"","kind":"limit","line":1,"message":"head -c 2M /dev/zero >big: file over 1M; --limits file_size=SIZE changes it","status":153,"type":"error"}
{"col":1,"command":"head -c 2M /dev/zero >big","kind":"status","line":1,"message":"exit status 153","status":153,"type":"error"}
```

| Key | Limit | Default of `--agent` |
|---|---|---|
| `pids` | Processes and threads that the session can add to those of the machine at its start. | `4096` |
| `memory` | Private memory of each process. | none |
| `file_size` | Size of each file that a process writes. | `64G` |

A `SIZE` is in bytes, or has `K`, `M`, `G` or `T` (powers of 1024). A script or an interactive shell has these limits only
with `--limits`.

- **A command that needs more** raises its own limit: the limits are soft. `ulimit -S -f unlimited` in the script does it, and so does
  `--limits file_size=1T` for the run. `--limits off` adds no limit, but those of a parent `psh --agent` stay: give a number.
- **`file_size` counts the holes of a sparse file**, and shared memory (`memfd_create`, such as the heap of a JVM with ZGC). So
  `truncate -s 100G`, a disk image or such a heap over 64 GiB needs `--limits file_size=...`.
- **Not each program at the limit of `file_size` gets the line of psh**: it is missing for one that `sh -c`, `make` or another script starts, for
  all but the last of a pipeline, and for one that ignores `SIGXFSZ`. The signs are the status 153 and the text `File too large`.
- **It is not a sandbox.** A program can raise its limits as `ulimit -S` does. Only `pids` can not be raised in a user namespace that starts
  later, such as a rootless container or a restricted profile with a namespace.
- **`pids` counts all processes of the user**, also those of other sessions, so a program outside the session can use up the room. Linux
  does not hold it for root. It needs `/proc/loadavg`: without it `--agent` has no default for `pids`, and `--limits pids=N` is an error.
- **At the limit of `pids`** psh ends all that the session started, also a server that left with `setsid` or `nohup`, and a bomb of another
  program. Then the shell and its subshells start no process, except in the `EXIT` trap of the shell. At the prompt and with
  `--repl` the shell stays, and the next input works. The one line goes to the standard error of the shell that meets the limit first: with
  `2>/dev/null` there, the status is the only sign: 254, or 137 when the shell first saw the end of a program beside. The processes get `SIGKILL`, with
  no time to clean up.
- **psh ends nothing when the session is not the cause**: another program fills the machine when less than half of the number are processes of the session
  after a fork of psh failed, and less than 90 % when psh only sees that the machine is full. The commands that find no room still fail with 254. So two
  bombs of other programs side by side can each stay below 90 %: both stay at the limit until one of them ends, or until `--timeout`.
- **`read` in the shell itself does not look for the limit**, so a bomb whose output it waits for stays at the limit until `--timeout`.
- **Do not set `--limits` for a login shell, a terminal server (`tmux`) or a desktop**: all that they start is one session, and ends together at the limit.
- **A run that leaves processes returns at once.** A second process of psh looks at the limit for up to 30 s, and ends with the last
  of them. It writes no line, and the status of the run is that of the script. The same process looks after an `exec`.
- **Not found at the limit:** a program that starts to grow more than 30 s after the end of the run or after an `exec`, one of another user (`sudo`), one that
  a daemon starts for you (`docker`, `systemd-run` without `--scope`), one that sets its limit of locks itself, and all of them
  in a restricted profile that hides `/proc`. The limit itself still holds there.
- **`memory` has no default**, because AddressSanitizer and ThreadSanitizer reserve terabytes and do not start with it.
- An `--rlimit` for the same resource wins.

### What the limits do not cover

Know the edges, because an agent that trusts a limit too far gets hurt:

- A builtin, a function, `exec` and the process of `$!` have no command timeout and no output cap. The whole-run
  `--timeout` still ends them.
- `--max-output` counts only what a program writes to the standard output that the shell got. Output that goes to a
  pipe, to a file, or into a command substitution is not counted, and standard error is never counted.
- `--rlimit` sets the soft and the hard limit to the same `N`. A process over its `cpu` limit gets `SIGKILL` (status
  137), not `SIGXCPU`.
- `--clean-env` is not a sandbox. `/proc/<pid>/environ` of the shell still shows the old variables, and a program can
  read any file the user can. Use restricted mode to stop that.
- An interactive shell refuses `--timeout`, `--cmd-timeout` and `--max-output`.
