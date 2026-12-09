# 0058: `psh --agent --repl`: try agent lines by hand

Status: accepted, 2026-12-09.

## Context

`--agent` is script mode with fixed defaults (0012): errexit, nounset, pipefail, no startup files, JSON errors.
It refuses to read commands from a terminal, because an interactive shell with errexit exits at the first
failed command. The user wants to type agent lines one at a time and see what an agent sees for each line:
stdout, stderr, the JSON error line and the status, with no script and no `-c`.

## Decision

- A new option `--repl`, only together with `--agent`. Without `--agent` it is a usage error.
- One shell for the whole session: variables, functions, `cd` and options carry over from line to line.
- The shell stays non-interactive (0012 holds): `$-` has no `i`, no startup file, no `config.lua`, no plugins,
  no job control, no IPC socket.
- psh reads one line at a time from standard input. When standard input is a terminal, it writes the prompt
  `agent> ` (and `...> ` for more lines) to standard error. A pipe works the same with no prompt, so tests do
  not need a terminal.
- Incomplete input (an open quote, `if` with no `fi`) reads more lines before it runs.
- Each complete input runs as a `-c` string would, in the session shell. A failure that ends an agent run
  (errexit, nounset, a syntax error, a special builtin error) writes its JSON error line as before, ends only
  that input, and the prompt comes back. `exit` and the end of input end the session with the last status.
- After each input psh writes `[status N]` to standard error.
- Programs that the session runs get standard input from `/dev/null`, as an agent's programs usually do. So a
  program that reads input does not take the next lines and does not stop on the terminal.
- `--cmd-timeout`, `--max-output` and the traces work for each input as they do for a run. `--timeout` (the
  end of the whole run) is refused with `--repl`.
- `psh --agent` with a terminal on standard input and no script, `-c` or `-s` says:
  `--agent: needs a script, -c, -s or --repl`.

## Consequences

- Mode detection gets one more case. The JSON error and trace schemas do not change.
- The REPL is a tool to look at agent behavior. It is not a second interactive mode: no line editor, no
  history, no completion.
