-- Makes the table `psh`. `host.call` runs in the current entry, so a function that a chunk keeps works later.
local host = ...

-- `require` reads the folders of loaded plugins only, never the current folder or a C module.
package.path, package.cpath = "", ""

-- A binary chunk can crash Lua, so the code of the user loads text only. The loader keeps the
-- original `load` for the bytecode that is embedded in psh (0049).
local load, loadfile = load, loadfile
host.load_binary = load
function _G.load(chunk, name, _, ...)
    return load(chunk, name, "t", ...)
end
function _G.loadfile(file, _, ...)
    return loadfile(file, "t", ...)
end
-- `require` of a module: the loader of Lua reads a binary chunk too.
package.searchers[2] = function(name)
    local file, err = package.searchpath(name, package.path)
    if not file then
        return err
    end
    local chunk, why = loadfile(file, "t")
    if not chunk then
        error("error loading module '" .. name .. "' from file '" .. file .. "':\n\t" .. why, 0)
    end
    return chunk, file
end
function _G.dofile(file)
    return assert(loadfile(file, "t"))()
end

-- The caller is the level 2, because each call of `check` is a tail call.
local function check(ok, ...)
    if ok then
        return ...
    end
    error(..., 2)
end

local function call(op)
    return function(...)
        return check(host.call(op, ...))
    end
end

local function view(op)
    return setmetatable({}, {
        __index = function(_, name)
            return check(host.call(op, name))
        end,
        __newindex = function(_, name, value)
            return check(host.call("set " .. op, name, value))
        end,
        __metatable = false,
    })
end

-- The functions that the shell calls live here: a key of `binds` is the bytes of a key, a list of
-- `hooks` is in the order of the calls of `psh.hook`.
local binds, hooks, busy = {}, {}, {}
host.binds, host.hooks, host.busy = binds, hooks, busy
local events = {
    startup = true, prompt = true, pre_exec = true, post_exec = true, cd = true,
    history_add = true, exit = true, not_found = true, ipc = true,
}
host.events = events

psh = {
    api = "0.1.0",
    var = view("var"),
    env = view("env"),
    opt = view("opt"),
    alias = call("alias"),
    run = call("run"),
    spawn = function(argv)
        local ok, raw = host.call("spawn", argv)
        if not ok then
            error(raw, 2)
        end
        -- The methods give the error as text, not as an error object that has a stack trace.
        return {
            call = function(_, method, params) return check(raw:call(method, params)) end,
            close = function() raw:close() end,
        }
    end,
    bind = call("bind"),
    editor = call("editor"),
    history = { search = call("history_search"), add = call("history_add") },
    args = {
        -- The value of the last `-<short>` or `--<long>` (long is optional) flag in `words`: the next word, or the rest
        -- of the same word (`-Cdir`, `--directory=dir`).
        flag = function(words, short, long)
            local found
            for at = 2, #words do
                local word = words[at]
                if word == "-" .. short or (long and word == "--" .. long) then
                    found = words[at + 1]
                elseif word:sub(1, 2) == "-" .. short then
                    found = word:sub(3)
                elseif long and word:sub(1, #long + 3) == "--" .. long .. "=" then
                    found = word:sub(#long + 4)
                end
            end
            return found
        end,
        -- With `flag` (`{ short, long }`), the shell code sees its value as `$FLAG`.
        from = function(command, flag)
            return function(words)
                local value = flag and psh.args.flag(words, flag[1], flag[2])
                local set = value and "FLAG=" .. psh.quote(value) .. "\n" or ""
                local found = {}
                for line in check(host.call("output", set .. command)):gmatch("[^\n]+") do
                    found[#found + 1] = { line:match("^([^\t]*)\t?(.*)$") }
                end
                return found
            end
        end,
    },
    complete = function(command, spec)
        -- The one for "*" is a function that gives the spec of a command that has none.
        if type(command) ~= "string" or type(spec) ~= (command == "*" and "function" or "table") then
            error("psh.complete: a command and a spec expected", 2)
        end
        host.specs[command] = spec
    end,
    -- One word as shell text. `'\''` is the one form of a `'` that every POSIX shell reads.
    quote = function(text)
        if type(text) ~= "string" then
            error("psh.quote: a string expected", 2)
        end
        return "'" .. text:gsub("'", "'\\''") .. "'"
    end,
    theme = call("theme"),
    json = call("json"),
    abbr = function(name, text, opts)
        return check(host.call(opts and opts.anywhere and "abbr anywhere" or "abbr", name, text))
    end,
}
-- The specs of `psh.complete`, and the ones of plugins and of psh, loaded at their first use.
host.specs, host.found = {}, {}
function host.wake() end
host.spec = host.wake

-- The functions of `psh.async`, by the place of the call.
local asyncs = {}

function psh.async(argv, fn)
    if type(fn) ~= "function" then
        error("a function expected", 2)
    end
    local place = host.from(host.owner)
    local ok, message = host.call("async", place, argv)
    if not ok then
        error(message, 2)
    end
    asyncs[place] = fn
end

function host.done(place, ...)
    local fn = asyncs[place]
    asyncs[place] = nil
    local ok, result = host.limited(fn, ...)
    if not ok then
        result = ok == nil and "the function of psh.async at " .. place .. " took over 1 s: stopped"
            or tostring(result)
        host.warn(result, true)
    end
end

function psh.hook(event, fn)
    if not events[event] then
        error(tostring(event) .. ": no such event", 2)
    elseif type(fn) ~= "function" then
        error("a function expected", 2)
    end
    hooks[event] = hooks[event] or {}
    local from = host.from(host.owner)
    local id = host.stat(true, event, from)
    table.insert(hooks[event], { fn = fn, fails = 0, id = id, from = from })
end

-- Runs the functions of `event`. False when one gave `false`. A hook that fails 3 times in a row is
-- turned off, and one that fires itself (a `cd` in a `cd` hook) does not run again.
function host.fire(event, ...)
    if busy[event] then
        return true
    end
    busy[event] = true
    local keep = true
    for _, hook in ipairs(hooks[event]) do
        if hook.fails < 3 then
            -- The stub of a lazy plugin has no `id`: its time is the load.
            local since = hook.id and host.now()
            local run = since and event ~= "exit" and host.limited or pcall
            local ok, result = run(hook.fn, ...)
            if ok == nil then
                result = "the " .. event .. " hook of " .. hook.from .. " took over 1 s: stopped"
            end
            if since then
                host.ran(hook.id, since)
            end
            if ok then
                hook.fails = 0
                keep = keep and result ~= false
            else
                hook.fails = hook.fails + 1
                host.warn(tostring(result))
                if hook.fails == 3 then
                    host.warn("the " .. event .. " hook failed 3 times: turned off")
                end
            end
        end
    end
    busy[event] = nil
    return keep
end

-- The functions stay here; the shell knows the names.
local commands = {}
host.commands = commands
function host.command(name, fn, opts)
    check(host.call("command", name, opts and opts.desc))
    commands[name] = fn
end
function psh.command(name, fn, opts)
    if host.staged and type(name) == "string" then
        table.insert(host.staged, { name, fn, opts })
    else
        host.command(name, fn, opts)
    end
end
function host.invoke(name, args)
    return commands[name](args)
end

-- The cells of the first `count` `rows` that formatters change, each as {row, column, text, style}, and the
-- first problem. A cell that is not there (null) has none. The first `skip` cells are done: a pass that
-- `os.exit` ended starts again after its cell (`host.tried`).
function host.format_cells(rows, count, skip)
    if skip == 0 then
        host.found, host.problem = {}, nil
    end
    local seen = 0
    for row = 1, count do
        local record = type(rows[row]) == "table" and rows[row] or {}
        for column, fn in pairs(host.formatters) do
            local value = record[column]
            if value ~= nil then
                seen = seen + 1
                if seen > skip then
                    host.tried, host.column = seen, column
                    local ok, text, style = host.limited(fn, value)
                    if ok and type(text) == "string" and (style == nil or type(style) == "string") then
                        host.found[#host.found + 1] = { row, column, text, style }
                    elseif not host.problem then
                        local why = ok == nil and "took over the time limit"
                            or ok and "a string and a style name expected"
                        -- Not `tostring`: the `__tostring` of an error object runs outside the time limit.
                        host.problem = column .. ": " .. (why or type(text) == "string" and text or "an error")
                    end
                end
            end
        end
    end
    return host.found, host.problem
end

-- The data commands (0051), in the data build only.
local data_commands = {}
function host.data_command(name, fn)
    check(host.call("data command", name))
    data_commands[name] = fn
end
function host.invoke_data(name, rows, args)
    return data_commands[name](rows, args)
end
if host.has_data then
    -- `psh.table { ... }` sets options (0052); `psh.table.format` sets a formatter for each column.
    local set, formatters, themes = call("table"), {}, {}
    host.formatters = formatters
    function host.table_theme(name, spec)
        check(host.call("table", spec, name))
        themes[name] = spec
    end
    psh.table = setmetatable({
        -- A named theme (0052). In a plugin load it waits for the end, but is checked at once.
        theme = function(name, spec)
            if type(name) ~= "string" or name == "default" or type(spec) ~= "table" then
                error("psh.table.theme: a name other than default and a table expected", 2)
            end
            local ok, why = host.call("table", spec, false)
            if not ok then
                error(why, 2)
            end
            if host.staged then
                table.insert(host.staged, { name, spec, theme = true })
            else
                host.table_theme(name, spec)
            end
        end,
        format = function(column, fn)
            if type(column) ~= "string" or fn ~= nil and type(fn) ~= "function" then
                error("psh.table.format: a column name and a function or nil expected", 2)
            end
            formatters[column] = fn
        end,
    }, {
        __call = function(_, options)
            local name = type(options) == "table" and options.theme
            if not name then
                return set(options)
            end
            local spec = themes[name]
            if not spec then
                error("theme: no such theme " .. tostring(name), 2)
            end
            local merged = {}
            for key, value in pairs(spec) do
                merged[key] = value
            end
            for key, value in pairs(options) do
                merged[key] = value
            end
            merged.theme = nil
            return set(merged)
        end,
        __metatable = false,
    })
    psh.data = {
        command = function(name, fn)
            if host.staged and type(name) == "string" then
                -- The error is in the plugin, so that it leaves no command.
                check(host.call("data command", name, true))
                table.insert(host.staged, { name, fn, data = true })
            else
                host.data_command(name, fn)
            end
        end,
    }
end

-- The parts of the prompt, each a list of segments with their text, and the async segments of all.
local parts, async = {}, {}

-- A segment has no text when its function gives none.
local function shown(value)
    return tostring(value or "")
end

-- Adds the segments of `value` to `part`, and the async ones to `commands` too.
local function add(part, commands, value)
    local kind = type(value)
    if kind == "string" then
        part[#part + 1] = { text = value }
    elseif kind == "function" then
        part[#part + 1] = { draw = value }
    elseif kind ~= "table" then
        error("a segment can not be a " .. kind, 0)
    elseif value.async == nil then
        for _, one in ipairs(value) do
            add(part, commands, one)
        end
    else
        local argv, render = value.async, value.render
        -- A function gives the list at each prompt, from the status, the jobs and the columns.
        local good = type(argv) == "function" or type(argv) == "table" and #argv > 0
        for _, arg in ipairs(type(argv) == "table" and argv or {}) do
            good = good and type(arg) == "string" and not arg:find("\0")
        end
        if not good then
            error("async: a list of strings expected", 0)
        elseif type(render) ~= "function" then
            error("render: a function expected", 0)
        end
        local segment = { text = shown(value.placeholder), argv = argv, render = render }
        part[#part + 1], commands[#commands + 1] = segment, segment
    end
end

function psh.prompt(spec)
    local from = host.from(host.owner)
    return check(pcall(function()
        local new, commands = { left = {}, right = {} }, {}
        for name, value in pairs(spec) do
            if name ~= "left" and name ~= "right" and name ~= "transient" then
                error(tostring(name) .. ": no such part of the prompt", 0)
            end
            new[name] = {}
            add(new[name], commands, value)
            for n, segment in ipairs(new[name]) do
                segment.id = segment.draw and host.stat(false, name .. " " .. n, from)
            end
        end
        parts, async = new, commands
        assert(host.call("prompt"))
    end))
end

local function text(part)
    local texts = {}
    for n, segment in ipairs(part or {}) do
        texts[n] = segment.text
    end
    return part and table.concat(texts)
end

-- Gives the texts of a new prompt (`ended` is 0), or of the same one after the command of the async
-- segment `ended` wrote `out`. Each function sees `status` as `$?`.
function host.prompt(status, ended, out, code)
    if ended > 0 then
        -- The text stays until the next command ends, maybe in another folder.
        async[ended].text = select(2, host.call("filter", shown(async[ended].render(out, code))))
    else
        for _, part in pairs(parts) do
            for _, segment in ipairs(part) do
                if segment.draw then
                    segment.text = shown(host.timed(segment.id, segment.draw))
                    host.call("status", status)
                end
            end
        end
        -- Below 0, the commands of the async segments stay.
        for n, segment in ipairs(ended == 0 and async or {}) do
            local argv = segment.argv
            if type(argv) == "function" then
                argv = argv(status, select(2, host.call("jobs")), select(2, host.call("columns")))
            end
            assert(host.call("start", n, argv))
        end
    end
    return text(parts.left), text(parts.right), text(parts.transient)
end
os.exit = call("exit")

-- The descriptors are the shell's: a buffer would hold bytes past a redirection or a fork, and
-- read bytes that belong to the next command.
io.stdin:setvbuf("no")
io.stdout:setvbuf("no")
