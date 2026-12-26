# The Lua API

Everything about the prompt, the keys and the colors is one Lua call away:

```lua
psh.editor { mode = "vi" }
psh.abbr("gco", "git checkout")
psh.use("starship")
```

`~/.config/pumice/config.lua` is plain Lua 5.4 with one global table, `psh`. The file runs in an interactive shell
only. An error prints the file and line, and the shell starts anyway with what was set before it. `psh.api` is the
version of this API (`"0.1.0"`).

Each call checks its arguments and raises a Lua error with a message that names the problem. Every example on this
page is tested as a `config.lua` on every change to pumice.
For worked examples, see the guides: [prompt](../guides/prompt.md), [hooks](../guides/hooks.md),
[completions](../guides/completions.md), [data commands](../guides/data-commands.md) and [plugins](../guides/plugins.md).

| Group | Names |
|---|---|
| [Editor and keys](#editor-and-keys) | `psh.editor`, `psh.bind`, `psh.history` |
| [Prompt and theme](#prompt-and-theme) | `psh.prompt`, `psh.theme` |
| [Aliases and abbreviations](#aliases-and-abbreviations) | `psh.alias`, `psh.abbr` |
| [Hooks and async](#hooks-and-async) | `psh.hook`, `psh.async` |
| [Completions](#completions) | `psh.complete`, `psh.args.flag`, `psh.args.from` |
| [Commands and variables](#running-commands-and-variables) | `psh.run`, `psh.quote`, `psh.spawn`, `psh.command`, `psh.var`, `psh.env`, `psh.json` |
| [Options](#options) | `psh.opt` |
| [Integrations](#integrations-and-plugins) | `psh.use`, `psh.plugin` |
| [Tables](#tables) | `psh.table`, `psh.table.theme`, `psh.table.format`, `psh.data.command` |

## Editor and keys

### `psh.editor(options)`

Sets the editing mode: `mode` is `"emacs"` (default) or `"vi"`. The same as `set -o vi` and `set -o emacs`.

```lua
psh.editor { mode = "vi" }
```

### `psh.bind(key, action)`

Binds a key to an action name, or to a function. The function gets the line and the cursor (a byte index) and gives
back the new line and cursor; `nil` keeps one of them. A function that returns nothing leaves the line as it is, so it
can run a program (the prompt comes back after it).

Key names: `ctrl-a` to `ctrl-z`, `alt-` and one character, `f1` to `f12`, `up`, `down`, `left`, `right` (also with
`ctrl-`), `home`, `end` and `delete`. An unknown key or action is an error.

```lua
psh.bind("ctrl-o", "UnixLineDiscard")
psh.bind("alt-u", function(line, cursor)
    return (line:gsub("ab", "AB")), cursor
end)
psh.bind("f5", function(line) return line .. " --help" end)
```

Action names (the readline names): `AcceptLine`, `Interrupt`, `EndOfFile`, `ReverseSearch`, `Complete`, `ClearScreen`,
`UpLineOrHistory`, `DownLineOrHistory`, `BackwardChar`, `ForwardChar`, `BackwardWord`, `ForwardWord`,
`BeginningOfLine`, `EndOfLine`, `DeleteChar`, `BackwardDeleteChar`, `KillLine`, `UnixLineDiscard`, `UnixWordRubout`,
`KillWord`, `BackwardKillWord`, `Yank` and `TransposeChars`.

### `psh.history.search(text, limit)` and `psh.history.add(line)`

`search` gives a list of the newest history lines that contain `text`, newest first, at most `limit` of them. `add`
puts a line in history.

```lua
psh.bind("ctrl-g", function()
    local found = psh.history.search("git", 3)
    io.stderr:write(table.concat(found, "\n"), "\n")
end)
psh.history.add("echo remembered")
```

## Prompt and theme

![A prompt with the folder and an async git branch, a clock on the right, and a short transient prompt](../demo/features/lua-prompt.gif)

### `psh.prompt(parts)`

Sets the prompt. `parts` has `left`, `right` and `transient`, each a segment. The transient prompt replaces the
others after you press Enter, so old lines stay short. A segment is one of:

- a string;
- a function that returns the text (it sees `$?` as the status of the last command);
- a list of segments;
- a table `{ async = argv, render = fn, placeholder = text }` that runs the program `argv` (a list of strings, or a
  function that gives one) outside the prompt. The prompt shows `placeholder` at once and the result of
  `render(output, status)` when the program ends, with no key from you.

```lua
psh.prompt {
    left = {
        function() return (select(2, psh.run("pwd")):gsub("\n", " ")) end,
        { async = { "git", "branch", "--show-current" },
          placeholder = "",
          render = function(out) return (out:gsub("\n", " ")) end },
        "> ",
    },
    right = function() return os.date("%H:%M") end,
    transient = "> ",
}
```

A function that fails prints its error once, and the prompt falls back to `PS1`. A program that writes over 64 KiB
fails the same way. The last `psh.prompt` call wins, and setting `PS1` later takes the prompt back.

### `psh.theme(colors)`

Changes colors. Each value is an SGR sequence such as `"\27[90m"`. The names: `command`, `unknown`, `keyword`,
`string`, `variable`, `operator`, `comment`, `error`, `suggestion`, `description` and `chosen`; and the table styles `table_border`, `table_index`,
`table_header`, `table_number`, `table_string`, `table_bool`, `table_nested` and `table_match` (the part of a cell that `find` matched).
An unknown name or a value that is not an SGR sequence is an error.

```lua
psh.theme { suggestion = "\27[90m", unknown = "\27[31;4m" }
```

## Aliases and abbreviations

### `psh.alias(name, value)`

The same as the `alias` builtin.

```lua
psh.alias("ll", "ls -lh")
```

### `psh.abbr(name, text, options)`

Expands `name` into `text` when you type a space or press Enter, in command position. With `{ anywhere = true }` it
expands at any word.

```lua
psh.abbr("gco", "git checkout")
psh.abbr("L", "| less", { anywhere = true })
```

## Hooks and async

![A cd hook, a slow command report, a hint for a missing command and a line kept out of history](../demo/features/lua-hooks.gif)

### `psh.hook(event, fn)`

Runs `fn` at an event. You can add more than one function for an event, and they run in the order of the calls. An
unknown event is an error. A function that fails three times in a row is turned off, and one that runs over one second
is stopped. For `history_add` a function that returns `false` keeps the line out of history.

| Event | When | Arguments of `fn` |
|---|---|---|
| `startup` | After the startup files | none |
| `prompt` | Before each prompt | the status of the last command |
| `pre_exec` | Before a command runs | the command line |
| `post_exec` | After it ran | the command line, the status, the seconds |
| `cd` | After a folder change | the old folder, the new one |
| `history_add` | A line goes to history | the line |
| `exit` | The shell ends | the status |
| `not_found` | A command was not found | the name, a list of arguments |
| `ipc` | `psh --ctl event` | the name, the data text or `nil` |

In an interactive shell, a command that is not found also gets `psh: did you mean 'NAME'?` on standard error, when a built-in, function, alias or program of `PATH` is one or two typing mistakes away. The status stays 127.

```lua
psh.hook("cd", function(old, new) io.stderr:write("now in ", new, "\n") end)
psh.hook("post_exec", function(command, status, seconds)
    if seconds > 10 then io.stderr:write(command, " took ", seconds, " s\n") end
end)
psh.hook("history_add", function(line) return not line:find("secret") end)
```

### `psh.async(argv, fn)`

Runs the program `argv` (a list of strings) in the background and calls `fn(output, status, errors)` when it ends. The
prompt does not wait. Use it in a hook that needs a slow command. Two calls from one place run one command, and the
program is stopped after one second or 64 KiB of output. Only in an interactive shell.

```lua
psh.hook("cd", function()
    psh.async({ "git", "rev-parse", "--short", "HEAD" }, function(out, status)
        if status == 0 then psh.env.GIT_HEAD = out:gsub("\n", "") end
    end)
end)
```

## Completions

![psh.complete with subcommands, flags and values, shown in the Tab menu](../demo/features/completion-specs.gif)

### `psh.complete(command, spec)`

Sets the completion spec of `command`. A spec is a table; every key is optional:

| Key | Meaning |
|---|---|
| `desc` | Text for the menu, for a subcommand |
| `flags` | A list of flags: `{ short = "v", long = "verbose", old = "verbose", desc = "...", arg = args, files = false }` |
| `subcommands` | A table from a name to a spec of the same shape |
| `args` | The words that can come: a list, or a function `fn(words, current)` that gives a list and, as a second value, `false` to stop file names |
| `files` | `false` stops the completion of file names |
| `wraps` | The name of a command whose spec is used too |
| `condition` | A function `fn(words)` that tells if this part applies |

An item of a list is a word, or `{ word, description }`. A flag `arg` takes the same kinds of value as `args`. The spec
of `"*"` is a function that gives the spec of a command that has none. A command with no spec completes files. A spec
file of a plugin or of psh reads its command name as `...` (`local command = ...`), so one file serves more commands.

```lua
psh.complete("deploy", {
    flags = { { short = "v", long = "verbose", desc = "say more" },
              { long = "env", arg = { "staging", "production" } } },
    subcommands = { up = { desc = "start" }, down = { desc = "stop" } },
})
```

### `psh.args.flag(words, short, long)`

Gives the value of the last `-<short>` or `--<long>` flag in `words` (`-Cdir`, `-C dir` and `--directory=dir` all work),
or `nil`. For a function `args`.

### `psh.args.from(command, flag)`

Gives an `args` function that runs the shell code `command` and uses each output line as a word (a tab splits the word
from its description). With `flag = { short, long }` the value of that flag is `$FLAG` in the code.

```lua
psh.complete("mygit", {
    args = psh.args.from("git branch --format='%(refname:short)'"),
    flags = { { short = "C", arg = psh.args.from("ls -d */") } },
})
```

## Running commands and variables

### `psh.run(code)`

Runs shell `code` in the current shell, and gives the status, the standard output and the standard error as text. It
changes the variables and the folder of the shell, and sees the aliases and functions of now.

```lua
local status, out, err = psh.run("echo hi; echo oops >&2")
```

### `psh.quote(text)`

Gives `text` as one shell word, in single quotes. A `'` in `text` is written as `'\''`. The value must be a string.

```lua
psh.run("cat -- " .. psh.quote("it's a file"))
```

### `psh.spawn(argv)`

Starts a helper program that speaks JSON lines on its standard input and output, and gives a handle. `argv[1]` is the
name of a program on `PATH` (no `/`). `handle:call(method, params)` writes `{"id":N,"method":...,"params":...}` and
gives the `result` of the reply, or raises the `error` text. `handle:close()` ends it.

```lua
psh.bind("ctrl-g", function()
    local helper = psh.spawn { "my-helper" }
    local answer = helper:call("lookup", { "a", 1 })
    helper:close()
    io.stderr:write(tostring(answer), "\n")
end)
```

### `psh.command(name, fn, options)`

Adds a shell command written in Lua. `fn(args)` gets the list of arguments, reads standard input with `io.read`,
writes with `io.write` or `print`, and returns the exit status (default 0). `options.desc` is a one-line description of the command. It works in pipelines and with redirections.

```lua
psh.command("hello", function(args)
    print("hello, " .. (args[1] or "world"))
end, { desc = "say hello" })
```

### `psh.var` and `psh.env`

Tables that read and write shell variables (`psh.var`) and exported ones (`psh.env`). Reading an unset name gives
`nil`, and assigning `nil` unsets it. A bad name, a read-only variable and a value with a NUL byte are errors.

```lua
psh.var.GREETING = "hi"
psh.env.EDITOR = "nvim"
```

### `psh.json(text)`

Reads JSON text and gives a Lua table. A second result is the list of the keys whose value was `null`.

```lua
local data = psh.json('{"a": 1, "b": null}')
```

### `os.exit(status)`

Ends the shell, as `exit`. `true` and `false` give 0 and 1.

## Options

`psh.opt` reads and writes the options that Lua owns. An unknown name is an error.

| Name | Type | Default | Meaning |
|---|---|---|---|
| `history_size` | number | `10000` | Lines kept in history (sets `HISTSIZE`) |
| `ignore_dups` | boolean | `true` | Do not keep a repeat of the last line |
| `ignore_space` | boolean | `true` | Do not keep a line that starts with a space |
| `hist_reduce_blanks` | boolean | `false` | Squeeze extra blanks in a line before it is kept |
| `ipc` | boolean | `true` | Open the control socket for `psh --ctl` |
| `timings_warn` | boolean | `true` | Warn once about a slow hook |

```lua
psh.opt.history_size = 50000
psh.opt.ignore_space = false
```

## Integrations and plugins

### `psh.use(name)`

Turns on a built-in integration when its program is on `PATH`, and does nothing otherwise. They load after
`.pshrc`, so a `PATH` set there counts. The names: `starship`, `oh-my-posh`, `zoxide`, `fzf`, `atuin`, `direnv`, `mise`,
`fnm`, `carapace`, `mcfly`, `television` (its program is `tv`), `navi`, `yazi`, `broot`, `ghostty` and
`command-not-found`. `ghostty` needs no program: it works when the terminal is Ghostty.
A key that two integrations bind goes to the last one `psh.use`: `Ctrl-R` of `fzf`, `atuin` and `mcfly`; `Ctrl-T` of
`fzf` and `television`. `navi` binds `Ctrl-G`; `yazi` adds the command `y` and `broot` the command `br`. The
`mcfly` search puts its line in the buffer, and Enter runs it.

```lua
psh.use("starship")
psh.use("zoxide")
```

### `psh.plugin(source, options)`

Adds a plugin: a git repository such as `"github.com/owner/repo"`, or a folder. `options.tag` pins a tag. Only in
`config.lua`, and a plugin loads only in an interactive shell.

```lua
psh.plugin("github.com/owner/repo", { tag = "v1.2" })
```

## Tables

These exist only in the `-full` build. Test for them with `if psh.table then`.

### `psh.table(options)`

Sets how `|>` prints tables on a terminal. `border` is `"rounded"`, `"light"`, `"heavy"`, `"ascii"`, `"markdown"` or
`"none"`. `index` and `header_rule` are booleans, `padding` is 0 to 4, and `styles` is a table of `table_*` colors, as
in `psh.theme`. `theme` applies a theme by name, and the other keys of the call win over it.

```lua
if psh.table then
    psh.table {
        border = "heavy",
        padding = 2,
        styles = { table_header = "\27[1;36m" },
    }
end
```

### `psh.table.theme(name, options)`

Saves `options` as a theme called `name`, to use with `psh.table { theme = name }`. `"default"` is taken.

```lua
if psh.table then
    psh.table.theme("dusk", { border = "heavy", header_rule = false })
    psh.table { theme = "dusk" }
end
```

### `psh.table.format(column, fn)`

Sets a function that turns each value of the column `column` into text. `fn(value)` gives the text, and the name of a style as
a second result. Pass `nil` to remove it.

```lua
if psh.table then
    psh.table.format("size", function(n)
        return string.format("%.1f KiB", n / 1024)
    end)
end
```

### `psh.data.command(name, fn)`

Adds a data command after `|>`. `fn(rows, args)` gets the rows as a list of tables and the arguments, and gives the
rows back. A name that psh has already is an error.

```lua
if psh.data then
    psh.data.command("top", function(rows, args)
        return { table.unpack(rows, 1, tonumber(args[1]) or 5) }
    end)
end
```
