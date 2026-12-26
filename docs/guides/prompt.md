# Build your prompt

`PS1` works as in any POSIX shell. `psh.prompt` in `config.lua` gives more: Lua functions, a right prompt, a short
prompt for old lines, and slow parts such as the git branch that never make you wait. This guide builds a prompt that
shows the status of a failed command, the folder, the branch and the time, then sets the colors of the line you type.

![A prompt with the folder and an async git branch, a clock on the right, and a short transient prompt](../demo/features/lua-prompt.gif)

## 1. The status of the last command

The `prompt` hook runs before each prompt with the status of the last command. Keep it, and show it only when it is
not 0:

```lua
local last = 0
psh.hook("prompt", function(status) last = status end)

local function status()
    if last == 0 then return "" end
    return "\27[31m" .. last .. "\27[0m "
end
```

`\27[31m` starts red and `\27[0m` ends it: a prompt part is plain text with escape codes.

## 2. The folder

A function runs each time the prompt is drawn. This one writes your home folder as `~`:

```lua
local function folder()
    local pwd, home = psh.var.PWD, psh.var.HOME
    if pwd == home then
        pwd = "~"
    elseif pwd:sub(1, #home + 1) == home .. "/" then
        pwd = "~" .. pwd:sub(#home + 1)
    end
    return "\27[1;34m" .. pwd .. "\27[0m"
end
```

## 3. The git branch, without a wait

A part with `async` runs a program outside the prompt. The prompt shows `placeholder` at once and redraws with what
`render(output, status)` gives when the program ends. Outside a repository git fails, and the part stays empty:

```lua
local branch = {
    async = { "git", "branch", "--show-current" },
    placeholder = "",
    render = function(out, code)
        if code ~= 0 or out == "" then return "" end
        return " \27[35m" .. out:gsub("\n", "") .. "\27[0m"
    end,
}
```

The difference, with a part that takes 1.5 s: run in a function it holds every prompt; as `async` the prompt
and your typing never wait.

![A prompt part that takes 1.5 s: first it holds every prompt, then as async the prompt and the typing never wait](../demo/features/async-prompt.gif)

## 4. Put it together

`left` is a list of parts. `right` goes to the right edge, and `transient` replaces the whole prompt once you press
Enter, so your scrollback keeps only the commands:

```lua
psh.prompt {
    left = { status, folder, branch, " > " },
    right = function() return os.date("%H:%M") end,
    transient = "> ",
}
```

```text
> mkdir -p src/app && cd src/app
> git init -q -b main
> false
1 ~/src/app main >                                      15:16
```

A part that fails prints its error once, and the prompt falls back to `PS1`. A `PS1=...` later in `~/.pshrc` takes
the prompt back, so set one or the other.

## 5. The colors of the line you type

`psh.theme` sets the colors of the highlighting and the suggestions:

```lua
psh.theme {
    command = "\27[1;36m",
    unknown = "\27[1;31;4m",
    string = "\27[33m",
    suggestion = "\27[2;35m",
}
```

![psh.theme: your colors for commands, unknown words, strings and suggestions](../demo/features/lua-theme.gif)

The other names are `keyword`, `variable`, `operator`, `comment`, `error`, `description` and `chosen`, plus the
`table_*` styles of `|>` tables. An unknown name is an error, so a typo shows at once.

## 6. Keys of your own

While you are in `config.lua`: `psh.bind` puts a key on an editor action or on a Lua function that changes the line.

```lua
psh.bind("ctrl-o", function(line) return line .. " | wc -l" end)
psh.bind("alt-u", function(line, cursor) return (line:gsub("%S+$", string.upper)), cursor end)
```

![psh.bind: your own keys, to an action or to a Lua function](../demo/features/lua-keys.gif)

More: [Prompt and theme](../config/lua.md#prompt-and-theme) and [Keys](../config/lua.md#editor-and-keys).
