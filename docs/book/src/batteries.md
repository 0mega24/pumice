# Batteries included

`psh` comes with more than a prompt. It can jump to folders, search history, load a directory's
environment and complete the flags of about thirty commands, and it ships the code for all of it. Nothing
here needs a plugin or a download. Most of it needs one line in your config, and the rest works at once.

| Part | What you get | Setup |
|---|---|---|
| [Integrations](batteries/integrations.md) | Sixteen tools (fzf, starship, zoxide, atuin and more) | One `psh.use` line each |
| [Completions](batteries/completions.md) | Tab for about thirty commands, and flags for any command with a man page | None for the shipped specs |
| [Prompt and tables](batteries/prompt-and-tables.md) | The prompt parts, and the table style of `\|>` | `psh.prompt`, `psh.table` |
| [Example configs](batteries/examples.md) | Starter files that turn the parts on | Copy the lines you want |

Integrations stay off until you ask for them. Completions and the default table style are on at once. An
integration checks its program when `psh` starts, so a tool you install later needs a new shell.

```lua
psh.use("starship") -- the prompt
psh.use("zoxide")   -- `z` and `zi` jump to folders you used
psh.use("fzf")      -- Ctrl-R history, Ctrl-T files, Alt-C folders
```

Put these lines in `~/.config/pumice/config.lua`. The
[Lua API](config/lua.md) lists every other call.
