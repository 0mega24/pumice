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
  stops it as Ctrl-C does: the Lua code fails at its next check, shell code of `psh.run` stops, and a program that
  `psh.run` waits for gets SIGINT. A user trap of `INT` does not run. The shell goes on with the next hook and with the
  line.
- A stopped hook counts as one failure: 3 in a row turn it off (0010).
- The limit is a timer that sends SIGALRM. The handler marks an interrupt, so each wait that Ctrl-C ends, ends here too,
  with no thread. A trap of `ALRM` is put back after the hook.
- A command of `psh.async` that still runs 1 s after its start, when a command of the prompt waits for it, is ended, and
  the shell writes `psh: async <where> took over 1 s: ended`. At the prompt it can run longer, as it blocks nothing.
- Async segments, helpers of `psh.spawn`, the loads of plugins and the `exit` hooks have no limit. A hook that waits for
  the reply of a helper is a hook that runs: the limit ends the call, which closes the helper, as Ctrl-C does.

1 s is far above what a prompt can bear (0017) and above the normal run of `direnv` or `git`, so only a hang or a
program that waits for the network or for input reaches it. The warning of 0045 at 50 ms tells of the slow hooks below.

Not decided now: an option for the 1 s. No known hook needs more, and `psh.async` is the way for slow work. An option
comes when a user has a case that `psh.async` does not cover.

Not part of this decision: hooks that are coroutines.

## Limits

- The check of the Lua code runs each 10,000 instructions. `os.execute` and `io.popen` of Lua wait through the limit.
- A program that ignores SIGINT holds the hook until it ends.
- A `cd` and a command on one line, `cd dir && make`, run with no wait between them. An integration that works at `cd`
  has not set its variables for the second command.

## Consequences

- The built-in direnv and mise integrations use `psh.async`. mise sets its variables after the first prompt starts, not
  when it loads, so a `psh.use` that follows it does not find a program that only the variables of mise put on `PATH`.
