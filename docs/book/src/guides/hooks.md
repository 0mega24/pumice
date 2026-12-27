# Automate with hooks

A hook is a Lua function that runs at an event: a folder change, a command that ends, a line that goes to history,
a command that is not found. This guide builds five small automations. Each one is a few lines of `config.lua`, and
each was run as written.

![A cd hook, a slow command report, a hint for a missing command and a line kept out of history](../img/features/lua-hooks.gif)

## Load a `.env` file when you enter a folder

The `cd` hook gets the old and the new folder. This one reads `NAME=value` lines from a `.env` file in the new
folder, exports them, and drops them again when you leave:

```lua
local loaded = {}
psh.hook("cd", function(old, new)
    for name in pairs(loaded) do psh.env[name] = nil end
    loaded = {}
    local f = io.open(new .. "/.env")
    if not f then return end
    for line in f:lines() do
        local name, value = line:match("^([%w_]+)=(.*)$")
        if name then
            psh.env[name] = value
            loaded[name] = true
        end
    end
    f:close()
    io.stderr:write("loaded .env\n")
end)
```

```text
psh> cd app
loaded .env
psh> echo $API_URL $MODE
http://localhost:8080 dev
psh> cd ..
psh> echo ${API_URL:-gone}
gone
```

Assigning `nil` to `psh.env.NAME` unsets the variable.

## Know when a long command ends

`post_exec` gets the command line, its status and how many seconds it ran. Ring the terminal bell for anything over
ten seconds, so you can work in another window:

```lua
psh.hook("post_exec", function(command, status, seconds)
    if seconds > 10 then
        io.stderr:write(string.format("\a%s: %.0f s, status %d\n", command, seconds, status))
    end
end)
```

## Keep secrets out of history

A `history_add` function that returns `false` keeps the line out of history:

```lua
psh.hook("history_add", function(line)
    return not line:find("TOKEN=")
end)
```

A line that starts with a space is not kept either, unless you set `psh.opt.ignore_space = false`.

## Help with a missing command

`not_found` gets the name and the arguments. psh already prints `did you mean` for a typo; this adds a way to get
the program:

```lua
psh.hook("not_found", function(name)
    io.stderr:write("not installed: try nix shell nixpkgs#", name, "\n")
end)
```

```text
psh> cowsay hi
psh: line 6: cowsay: not found
not installed: try nix shell nixpkgs#cowsay
```

## Slow work without a slow prompt

A hook must be quick: one that runs over a second is stopped. One that fails three times in a row is
turned off, so a broken hook cannot keep the shell slow:

![A hook that hangs is stopped after one second, turned off after three times, and the shell is fast again](../img/features/slow-hook.gif)

`psh.async` runs a program in the background and calls
your function with its output when it ends, so the prompt never waits. This keeps the git branch in a variable:

```lua
psh.hook("cd", function()
    psh.async({ "git", "rev-parse", "--abbrev-ref", "HEAD" }, function(out, status)
        psh.env.GIT_BRANCH = status == 0 and out:gsub("\n", "") or nil
    end)
end)
```

For a prompt segment, the `async` part of [`psh.prompt`](../config/lua.md#pshpromptparts) does the same without a
variable.

## Events from outside

The `ipc` hook runs when another program sends `psh --ctl event NAME DATA`. A build script can tell your shell that
it is done:

```lua
psh.hook("ipc", function(name, data)
    if name == "build" then io.stderr:write("build: ", data or "", "\n") end
end)
```

```sh
make && psh --ctl --all event build "done, all tests pass"
```

Send it from another terminal, an editor or a script: a shell answers only at its prompt, so a shell that sends to
itself waits for itself. See [Control a running shell](../ipc.md).

## Hooks that you have from bash or zsh

`PROMPT_COMMAND`, `precmd`, `preexec` and `chpwd` work in `~/.pshrc` as they are: see [Hooks from bash and
zsh](../interactive.md#hooks-from-bash-and-zsh).

## All the events

| Event | When | Arguments |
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

A hook that fails three times in a row is turned off, and `timings` shows how long each hook took. More: [Hooks and
async](../config/lua.md#hooks-and-async).
