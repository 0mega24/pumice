# 0045: `timings`, where the time of a shell goes

Status: accepted, 2026-11-30.

## Context

A user with many plugins must see what makes the shell slow. zsh has `zprof`, which a user turns on before the problem.
0017 gives the budgets of the start and of a redraw, but no way to see which part of a configuration uses them.

## Decision: what is recorded

An interactive shell records always, with one read of the monotonic clock before and after each step. A run of a hook or
of a segment goes into a store that does not grow. Script mode records nothing.

- Start, until the first prompt: `lua prelude`, `config.lua` as a whole (with the plugins that load with it), `.pshrc` as
  a whole, and `first prompt`, the time from the start of the process to the first draw. A `reload` adds nothing.
- Each load of a plugin and of a `psh.use` integration: its time, the time since the start, and the trigger (`start`,
  `psh.use`, `command <name>`, `completion <command>` or `event <event>`).
- Each run of a hook. A hook is known by its event and the place of its `psh.hook` call: `file:line`, or
  `plugin <name>:line` for one that a plugin registers while it loads. Two hooks with the same event and place count as
  one. The stub that loads a lazy plugin at an event is no hook: its time is the load of the plugin.
- Each draw of a sync segment, known by its part and number and the place of the `psh.prompt` call.
- Each async segment from the start of its command to its reply, known by its program. A command that a new prompt ends
  has no reply and does not count.

For each hook and segment the shell keeps the count, the total and the slowest run, and the last 64 runs of all of them.

Not recorded: the time of each line of `config.lua`. The plugins and the hooks are the parts that a user can move or
remove, and a line profile would need an instruction hook that slows each start.

## Decision: the output

- `timings` prints the parts `start`, `plugins`, `hooks` and `segments`, each with the slowest row first (for hooks and
  segments, by the slowest run). Times are in ms with two decimals. The `start` part gives each step as a percent of the
  first prompt. The steps overlap: `first prompt` contains all, and `config.lua` contains `lua prelude`.
- Hooks and segments with no run since the last reset are not listed.
- `timings --json` prints one object with the same four parts, each a list of objects with the names of the columns:
  `start` (`ms`, `percent`, `step`), `plugins` (`ms`, `at_ms`, `plugin`, `trigger`), `hooks` (`ms`, `total_ms`, `count`,
  `event`, `from`) and `segments` (`ms`, `total_ms`, `count`, `segment`, `from`). It also has `runs`, the last 64 runs,
  oldest first (`ms`, `name`, `from`). `percent` is `null` in a shell that drew no prompt.
- `timings --reset` clears the numbers of the hooks and the segments. The start and the plugins stay.
- Other arguments: a usage error, status 2. In a shell that is not interactive: an error, status 1. Posix mode and
  restricted mode do not find the built-in, and a command of `psh.command` with the same name keeps its place.

## Decision: the warning

A hook or a sync segment that takes more than 50 ms writes one line before the next prompt:
`psh: hook <event> from <where> took <n> ms (timings)`, or `psh: segment <part> <n> from <where> took <n> ms (timings)`.
Once per hook or segment in a session; `--reset` does not change that. `psh.opt.timings_warn = false` turns it off.

50 ms is the target of 0017 for the whole start, and about where a user feels a delay after Enter. The 16 ms of 0017 is
for the redraw after a key, which runs no hook and no segment: a limit that low would warn about each hook that runs a
program. An async segment gets no warning, because it does not block the prompt.

## Consequences

- `timings` is a new built-in of an interactive shell. In a script, it hides a program with that name.
- A time limit for hooks and async hooks are not part of this decision.
