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
- **Limits**: `--timeout`, `--cmd-timeout`, `--max-output` and `--rlimit`.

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

`kind` `limit` comes from `--max-output`, `--rlimit` or a shell that has no memory, and `timeout` from the two timeouts. A
restricted shell adds the kind `restricted`.

When the system has no room for a process, psh tries again for about 1 s. Then the script ends with status 254:

```json
{"col":1,"command":"","kind":"exec","line":1,"message":"fork: Resource temporarily unavailable","status":254,"type":"error"}
```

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
| `--rlimit cpu=N,as=N,nofile=N` | `setrlimit` for the shell and its children. |
| `--clean-env`, `--env NAME` | Keep only `PATH`, `HOME`, `LANG`, `TERM` and the names you list. |

A timeout sends `SIGTERM` to the process group, then `SIGKILL` after two seconds, and the status is 124 as for
`timeout(1)`. A command timeout gives two lines: the `timeout` and the `status` of the dead process.

```console
$ psh --agent --cmd-timeout 1 -c 'sleep 3'
{"col":1,"command":"sleep 3","kind":"timeout","line":1,"message":"timeout","status":124,"type":"error"}
{"col":1,"command":"sleep 3","kind":"status","line":1,"message":"exit status 124","status":124,"type":"error"}
```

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
