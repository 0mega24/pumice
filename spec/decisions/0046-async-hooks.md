# 0046: async hooks and a time limit for hooks

Status: accepted, 2026-11-30. Extends the hooks of 0010.

## Context

A hook runs before the shell goes on. An integration that runs a slow program in a hook, such as `direnv export json`
at each prompt, holds the prompt for that time. A hook that hangs holds the shell until the user presses Ctrl-C.

## Decision: `psh.async(argv, fn)`

- `argv` is a list of strings. The program starts as the command of an async prompt segment: its own process group, no
  input, standard output on a pipe, at most 64 KiB of it, and SIGTERM then SIGKILL when the shell ends it.
- Standard error goes to a file with no name, not to the terminal: a message would go into the line that the user types.
- When the command ends, the shell calls `fn(out, code, err)`: the standard output, the exit status, and the first
  64 KiB of the standard error.
- Only in an interactive shell. Elsewhere it is an error.
- One command runs for each place, which is the file and line of the call. A call ends the command that its place still
  runs, and the function of that one does not run. Fast `cd`s do not pile up.

## Decision: when the function runs

- While the editor waits for a key at a `PS1` prompt, as an async segment gets its reply. A new prompt waits up to 30 ms
  for a command that just started, so a fast one answers before the prompt shows.
- Before a command of the prompt runs, ahead of the `pre_exec` hooks. The shell waits for each command of `psh.async`
  that runs then, so a command never runs with the old environment of direnv or mise. A command that a function starts
  during this wait is not waited for: a function that starts itself again would hold each Enter.
- A new prompt does not end these commands, as it ends the ones of the segments.
- At the prompt, what the function writes goes above a new prompt line. The shell then draws the sync segments again.
  When the function set a variable or the prompt, the async segments start again too, so that they see the new
  environment.
- The time of each command is in `timings` as an `async` segment, under its place (0045).

## Decision: the time limit, 1 s

- Each run of a hook of `psh.hook`, of any event but `exit`, and each function of `psh.async` has 1 s. Then the shell
  stops it: the Lua code fails at its next check, shell code of `psh.run` stops, and the programs that it waits for get
  signals, as below. A user trap of `INT` does not run. The shell goes on with the next hook and with the line.
- A stopped hook counts as one failure: 3 in a row turn it off (0010).
- The limit is a deadline that the shell holds, with no timer, no signal handler and no thread. The Lua code checks it
  each 10,000 instructions. Each wait of the shell in a hook ends at it:
  - a program that `psh.run` waits for;
  - the output of `$(...)` and of `psh.args.from`;
  - the input of `read`, and `wait`, whose jobs run on;
  - the reply of a `psh.spawn` helper.
- A program that starts during a hook gets a process group of its own, so a signal reaches all that it starts and never
  the shell. At the deadline the group gets SIGINT and SIGCONT, as a stopped program gets SIGINT only after SIGCONT.
  500 ms later it gets SIGKILL, also when the program that the shell waits for ended on SIGINT and another process of
  its group did not. The shell waits for that group until then.
- A Ctrl-C in a hook sends the same SIGINT and SIGCONT to a group that has not the terminal.
- A process that left the group can hold the pipe of a `$(...)`. The shell stops reading 1 s after the deadline.
- A command of `psh.async` that still runs 1 s after its start, when a command of the prompt waits for it, is ended, and
  the shell writes `psh: async <where> took over 1 s: ended`. At the prompt it can run longer, as it blocks nothing.
  An ended command gets SIGKILL 500 ms after SIGTERM, also while the shell waits for a command.
- Async segments, helpers of `psh.spawn`, the loads of plugins and the `exit` hooks have no limit. A hook that waits for
  the reply of a helper is a hook that runs: the limit ends the call, which closes the helper, as Ctrl-C does.

Rejected: a timer that sends SIGALRM. It ends each blocked call, but it takes `ALRM` from the user: a `trap` of the hook
is lost, a program that the hook starts does not inherit an ignored `ALRM`, and a script that `exec` runs keeps the
timer. It also signals only the direct child, so what the child started runs on.

1 s is far above what a prompt can bear (0017) and above the normal run of `direnv` or `git`, so only a hang or a
program that waits for the network or for input reaches it. The warning of 0045 at 50 ms tells of the slow hooks below.

Not decided now: an option for the 1 s. No known hook needs more, and `psh.async` is the way for slow work. An option
comes when a user has a case that `psh.async` does not cover.

Not part of this decision: hooks that are coroutines.

## Limits

- The check of the Lua code runs each 10,000 instructions. `os.execute` and `io.popen` of Lua wait through the limit.
- A redirection that blocks, such as the open of a FIFO with no writer, is not stopped.
- With no job control, and in `$(...)`, a program of a hook is not in the group that has the terminal. A program that
  reads the terminal or changes its mode stops, and runs no more until the limit ends it.
- With job control, a program of a hook that stops stays as a stopped job.
- The shell sends the signals while it waits for a program. A group that it does not wait for gets none: the one of a
  job of `&`, or what a program that ended before the time was over left behind.
- The shell ends a `psh.spawn` helper with SIGKILL only (`close`, a reload, the time limit, the end of the shell), so a
  helper starts with SIGTERM not blocked: one that another process sends before the helper has its own actions is lost.
- A loop of built-ins that waits for nothing delays the SIGKILL of an ended `psh.async` command.
- A `cd` and a command on one line, `cd dir && make`, run with no wait between them. An integration that works at `cd`
  has not set its variables for the second command.

## Consequences

- The built-in direnv and mise integrations use `psh.async`. mise sets its variables after the first prompt starts, not
  when it loads, so a `psh.use` that follows it does not find a program that only the variables of mise put on `PATH`.
