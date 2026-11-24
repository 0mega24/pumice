-- `psh.plugin` declares a plugin in `config.lua`. After that, `host.load` loads each one now, or at the
-- first use of what its `lazy` names.

local host = ...
host.plugins = {}

-- The plugins that loaded, and the ones that wait for a completion, by command.
local loaded, waiting, seen = {}, {}, {}

-- Runs the code of `plugin`, once. Gives the messages for the user, or nil.
local function start(plugin)
    if plugin.started then
        return nil
    end
    plugin.started, plugin.failed = true, true
    local lines, missing = {}, {}
    for _, program in ipairs(plugin.requires) do
        local _, found = host.call("program", program)
        missing[#missing + 1] = not found and program or nil
    end
    local head = "plugin " .. plugin.name .. ": "
    if #missing > 0 then
        lines[1] = head .. "not found: " .. table.concat(missing, " ")
    end
    -- A built-in integration has its code and no folder.
    local base = (plugin.dir or "") .. "/lua/"
    local paths = plugin.dir and base .. "?.lua;" .. base .. "?/init.lua;" or ""
    package.path = paths .. package.path
    -- Its commands wait for the end of its code, so that a plugin that fails has none.
    local outer, staged = host.staged, {}
    host.staged = staged
    -- A `require` of its name in its own code does not run it again.
    local before = package.loaded[plugin.name]
    package.loaded[plugin.name] = true
    local file = base .. plugin.name .. "/init.lua"
    local ok, result = pcall(function()
        if plugin.code then
            return assert(load(plugin.code, "=" .. plugin.name, "t"))()
        end
        return assert(loadfile(file, "t"))()
    end)
    host.staged = outer
    if ok then
        plugin.failed = nil
        package.loaded[plugin.name] = result == nil or result
        -- A command that had no spec can have one now.
        host.found = {}
        loaded[#loaded + 1] = plugin.dir and plugin or nil
        for _, command in ipairs(staged) do
            host.command(table.unpack(command, 1, 3))
        end
    else
        package.loaded[plugin.name] = before
        local from, to = package.path:find(paths, 1, true)
        package.path = package.path:sub(1, (from or 1) - 1) .. package.path:sub((to or 0) + 1)
        local err = tostring(result)
        local placed = err:find("%.lua:%d+: ") or err:find(file, 1, true)
        lines[#lines + 1] = head .. (placed and "" or file .. ": ") .. err
    end
    return lines[1] and table.concat(lines, "\npsh: ")
end

local function report(message)
    if message then
        io.stderr:write("psh: ", message, "\n")
    end
end

local function wait(plugin)
    local commands, hooks = host.commands, host.hooks
    local function load()
        report(start(plugin))
    end
    for _, event in ipairs(plugin.events) do
        if not host.events[event] then
            return "plugin " .. plugin.name .. ": " .. event .. ": no such event"
        end
        hooks[event] = hooks[event] or {}
        table.insert(hooks[event], 1, { fn = load, fails = 0 })
    end
    for _, name in ipairs(plugin.commands) do
        local function stub(args)
            local message = start(plugin)
            report(message or plugin.failed and "plugin " .. plugin.name .. " did not load")
            if plugin.failed then
                return 1
            elseif commands[name] == stub then
                error("plugin " .. plugin.name .. " has no command " .. name, 0)
            end
            return commands[name](args)
        end
        if not commands[name] then
            psh.command(name, stub)
        end
    end
    for _, command in ipairs(plugin.completions) do
        waiting[command] = waiting[command] or {}
        table.insert(waiting[command], plugin)
    end
end

-- Loads the plugins that wait for a completion of `command`.
function host.wake(command)
    for _, plugin in ipairs(waiting[command] or {}) do
        local message = start(plugin)
        if message then
            -- The editor shows it below the line.
            error(message, 0)
        end
    end
end

-- The chunk of the spec of `command` in a plugin that loaded.
function host.spec(command)
    for _, plugin in ipairs(command:find("/", 1, true) and {} or loaded) do
        local path = package.searchpath(command, plugin.dir .. "/completions/?.lua", "")
        if path then
            return assert(loadfile(path, "t"))
        end
    end
end

function psh.plugin(source, opts)
    local tag = (opts or {}).tag
    if type(source) ~= "string" or tag and type(tag) ~= "string" then
        error("psh.plugin: a source and options expected", 2)
    end
    table.insert(host.plugins, { source = source, tag = tag })
end

-- The integrations of `psh.use` calls in `config.lua`, which load after the last startup file: `.pshrc` sets
-- `PATH` after `config.lua` (0003).
local queue = {}

local function enable(name, code)
    if name == "command-not-found" or select(2, host.call("program", name)) then
        report(start({ name = name, code = code, requires = {} }))
    end
end

-- `psh.use(name)` turns on a built-in integration when its program is on `PATH`.
function psh.use(name)
    local ok, code = host.call("integration", name)
    if not (ok and code) then
        error(tostring(name) .. ": no such integration", 2)
    elseif queue then
        table.insert(queue, { name, code })
    else
        enable(name, code)
    end
end

function host.use()
    local waiting = queue
    queue = nil
    for _, one in ipairs(waiting) do
        enable(one[1], one[2])
    end
end

function host.load()
    function psh.plugin()
        error("psh.plugin: only in config.lua", 2)
    end
    for _, plugin in ipairs(host.plugins) do
        local ok, found = host.call("plugin", plugin.source, plugin.tag or "")
        if not ok then
            report(found)
        elseif not seen[found.name] then
            seen[found.name] = true
            for key, value in pairs(found) do
                plugin[key] = value
            end
            local lazy = #plugin.commands + #plugin.completions + #plugin.events > 0
            report((lazy and wait or start)(plugin))
        end
    end
end
