# 0064: limits of processes, memory and file size for a session

Status: accepted, 2026-12-26. Changes 0012: `--agent` has limits by default. Changed 2026-12-27: at the limit of `pids` psh ends the session (0065).

## Context

A fork bomb, a runaway allocation or a file that fills the disk takes the machine down, also when a tool started it by mistake under
`--agent`. The guard (0040) stops the simple fork bombs only. A build is far below the limits: `make test` of this repo has 473 tasks at its
peak, a build under 30.

## Decision

- `--limits pids=N,memory=SIZE,file_size=SIZE` in each mode; `--limits off` sets none, and those of a parent stay. `K`, `M`, `G` and `T` are powers of 1024. An
  unknown key and a number that is bad or zero are usage errors. So is an asked limit that can not be set, such as `pids` with no
  `/proc/loadavg`. A default that can not be set is left out with no message.
- `--agent` has `pids=4096,file_size=64G`, also for each of the two that `--limits` does not name. A script and an interactive shell have none.
- The means are `RLIMIT_NPROC`, `RLIMIT_DATA` and `RLIMIT_FSIZE`. A limit for the whole session, with a sum of the memory, needs a cgroup and is
  a later step.
- Only soft limits, so that a command can say `ulimit -S`. A default is never above the soft limit that is there. An asked value can be, up
  to the hard limit. `--rlimit` is set later and wins; it gets the names `data`, `fsize` and `nproc`.
- It is a limit against mistakes, not a sandbox: a program can raise its soft limits. Linux does not hold `RLIMIT_NPROC` for root.
- `pids` is the exception. A user namespace keeps the soft limit of its start as its ceiling, so no program can raise it in a restricted profile with
  a namespace or in a rootless container started by the session. There psh does not know the limit as its own: it holds, with the text of 0063.

`pids`:

- The kernel compares `RLIMIT_NPROC` with all tasks of the user, so the limit is `N` more than the tasks at the start. psh adds the tasks of
  the whole host, from `/proc/loadavg`, which takes 4 us. To count those of the user in `/proc` takes 0.3 ms with 300 processes, the
  whole budget of the start. It is also wrong in a container, where `/proc` hides tasks that the kernel counts. The limit is looser by the tasks of
  others, some hundreds.
- A nested `psh --agent` needs no mark: its default is the smaller one of its own number and the soft limit that is there.
- After the tries of 0063 for `EAGAIN`, psh looks for the cause. It forks once more as it is: when that works, the room was back, and the
  script goes on with this child. Else it raises its soft limit to the hard one and forks again. When that works, and one more fork with
  the first limit fails, the failure was from the limit of the session, and the message names it. When the raised one fails too, another limit stopped it (a cgroup, the hard limit), and the text of
  0063 stays. So it does, with no look, when the script or a parent set the limit, and when Ctrl-C or the end of a hook's time stops the tries.
- In a full cgroup with many shells the answer can be wrong: the raised fork can get a place that just came free, and the message names the session.
- One shell looks at a time, and the others wait for its answer: a bomb gets no more room, and no shell ends with no line for a limit that is
  not of the session. A shell that was killed while it looked holds the others for 1 s, then the next one looks.
- The first shell that meets the limit writes the line, and then no shell of the session starts a process: each ends at its next fork with
  254 and no line. They share one page of memory for that, which a program started by `exec` does not have. Without this, a bomb of
  two functions refilled each free place: it wrote 150,000 lines in 10 minutes and did not end.
- The shell itself (`$$`) can still start programs in its `EXIT` trap, whichever shell met the limit. At the prompt and with `--repl` the next input starts anew, before its `pre_exec` hook, and so do
  the `post_exec` and `prompt` hooks after a command.

`memory` has no default. `ulimit -S -d` at 50 % of the memory (12 GB of 24), each program with a small task that ends well with no limit:

| Program | Result |
|---|---|
| AddressSanitizer: C with gcc and clang, Rust | Fails: reserves 15 TB |
| ThreadSanitizer: C with gcc and clang, Rust | Fails: reserves 35 TB |
| MemorySanitizer: C with clang | Fails: reserves 16 TB |
| `qemu -m 16G`, no guest | Fails, and uses little of it |
| `qemu -m 1G`, Go, Go with `-race`, Java 25, node 24, python with numpy, ghc and its program, chromium headless | Works |

Texts, on standard error, or with `--json-errors` one line of the kind `limit`, which comes from the error and not from its text:

| Event | Text |
|---|---|
| A fork at the limit, then status 254 | `limit: more than 4096 new processes of this user; --limits pids=N changes it` |
| A program that SIGXFSZ ended | `<command>: file over 64G; --limits file_size=SIZE changes it` |
| A built-in at the limit | `<built-in>: write error: File too large; --limits file_size=SIZE changes it` |
| No memory | `out of memory; --limits memory=SIZE changes it`, with no allocation |

## Consequences

- An `--agent` run that needs more than 4096 processes, or a file over 64 GiB, fails until it says so. The size counts holes
  and shared memory: `truncate -s 100G`, a disk image, the heap of a JVM with ZGC.
- Processes of the user outside the session count too. Many new ones there can stop the session.
- After the limit of `pids`, a subshell and its parent both end, where 0063 lets the parent go on.
- The one line goes to the standard error of the shell that meets the limit first. With `2>/dev/null` there, only the status 254 is left.
- Programs that the session started stay: psh does not end the `sleep` of `while :; do sleep 60 & done`.
- A bomb of another program (`bash bomb`), or of new shells (`psh "$0" & psh "$0"`), stays at the limit but does not end, with one line for each process
  that fails. `--timeout` ends it only when the shell still runs at that time: such a bomb often outlives its first process. To end it for
  sure needs the cgroup.
- `memory` is for each process. Many processes below it can fill the machine.
- `file_size` is for each file. Many files below it can fill the disk.
