# 0065: the limit of processes ends the session

Status: accepted, 2026-12-27. Changes 0064: at the limit of `pids` psh ends what the session started.

## Context

With 0064 a fork bomb of another program, or of new shells, stays at the limit and does not end, also after the shell. Its processes
leave the process group (`set -m`), the kernel session (`setsid`) and the parent (`nohup`, a double fork), so no signal to a group and no walk from parent to
child finds them all. `--timeout` missed the jobs with a group of their own.

## Decision

The mark:

- The shell sets its soft `RLIMIT_LOCKS` to a number of its own: its PID, the time of its start, and one bit when it looks for `pids`. Linux does not use this limit since 2.4. Each
  process that the session starts inherits it, over `fork`, `exec`, `setsid` and `env -i`, and `prlimit` reads it from another process of the same user.
- It is there with `--limits pids=N`, with the default of `--agent`, and with `--timeout`. `--limits off` sets none.
- A nested psh keeps the mark that it finds only while the shell of that mark lives and looks for `pids`: then that shell looks for all. Else the nested one
  makes its own: below an outer `--timeout`, in a server whose first shell is gone, and after an `exec`. Then the outer `--timeout` does not find what left the
  process group inside the nested psh. A nested psh that keeps the mark ends only the process group at its own `--timeout`, and no other program at a lower `pids` of its own.
- `ulimit -w` shows the number. A program can set its own limit and is then not found: this is no sandbox, as in 0064.

At the limit of `pids`:

- A shell of the session whose fork fails there writes the line of 0064, which now says that psh ends the session, and then ends it. The shells that it
  comes from stay: they end by themselves, with their status and their `EXIT` trap.
- Other programs do not tell psh. So the shell looks each 250 ms while it waits: are there as many tasks as the limit permits? A failed fork is no
  sign, because a bomb leaves a place free most of the time.
- Only when enough of the number are of the session. With less, another program fills the machine, and psh ends nothing. After a failed fork the half is
  enough: the kernel gave the proof. A look only knows the tasks of the machine, also those of other users, so it asks for 90 %. A bomb alone has them all.
- Threads count as the kernel counts them when psh looks through the range of the IDs (the first 42 s and 10,000 new IDs), and not when it reads `/proc`.
- To end it, each process gets `SIGSTOP` first, until three looks find no new one, then `SIGKILL`. A fork that runs while its process gets the signal
  makes one more process: with one look less, some bombs grew again.
- That stop is none of a user: no shell of the session copies it or reports a job. A program that `exec` put in the place of the shell gets only
  `SIGKILL`, because its parent, perhaps another shell, would see the stop.
- Before a signal psh takes a descriptor of the process, looks at the mark again, and sends the signal through the descriptor, so that a new process with
  the same ID gets none. PID 1 and the shell get none.
- The shell of a prompt and of `--repl` stays, and the next input works.

After the shell:

- When it leaves processes of its session, a second process looks for the limit for up to 30 s, each 100 ms. It ends with the last of them. It has no
  descriptor, no mark and a kernel session of its own, so the caller gets its answer at once.
- `exec` of a program in the shell itself starts the same process before. It is no child of the new program, which can wait for all of its children.

`--timeout` ends the marked processes in the kernel session of the shell: `SIGTERM` together with the process group, and `SIGKILL` 2 s later for all. One that left with `setsid` lives:
build tools start servers so (`sccache`, `gradle`), and other work uses them. `--cmd-timeout` does not change.

Why not the others:

| Way | Reason |
|---|---|
| A child subreaper | The orphans of all commands become children of the shell: `wait` and process substitutions change, and it must outlive the shell |
| A cgroup | Needs a delegated one, which ssh and containers often do not have. It is the right means for the sum of the memory: a later step |
| The environment | `env -i` drops it |
| A process that looks during the whole run | One more process for each run |

## Consequences

- The cost for a run: 0.16 ms for `:`, 0.3 ms for ten programs. A run that leaves processes or uses `exec` starts one process more.
- A bomb of shells or `sleep` ends in 2 to 13 s at the default of 4096. A tight `fork` loop in C takes the processor from psh and needs 11 to 45 s.
- A server that a run started ends too when the run meets the limit.
- When a child of the shell met the limit, the shell can end some milliseconds before the last process.
- After the shell the line of the limit is missing, and the status is that of the script. A program from `exec` ends by `SIGKILL` (137) with no line.
- A program that begins to grow more than 30 s after the end of the shell, or after an `exec`, stays at the limit and does not end.
- Not found: processes of another user (`sudo`), those that a daemon starts (`docker`, `systemd-run` without `--scope`), and all where a restricted profile
  hides `/proc`. There 0064 stays as it is.
- A shell that a signal ends starts no process that looks.
- A shell that runs only its own built-ins, with a bomb of another program in the background, does not look before its next wait or its end. `read` is a
  built-in too: a look in it made a loop over the lines of a file 23 % slower, and one over the output of a program two times slower.
- Two bombs of other programs side by side can each have less than 90 % of the number. Then both stay at the limit until one of them ends.
- For root the kernel does not hold the limit, but psh looks for the number of tasks and ends the session there too.
- Two sessions that start at the same time while one of them grows have limits that count the tasks of the other.
