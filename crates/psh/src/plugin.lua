-- `psh.plugin` declares a plugin in `config.lua`, and `psh.use` an integration. `loader.lua` loads
-- them.

local host = ...
host.plugins = {}

-- `loader.lua` compiles at the first load: it is a large part of a start with no plugin and no
-- integration.
local function loader()
    if not host.enable then
        select(2, host.call("loader"))(host)
    end
    return host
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

-- The programs whose name is not the name of the integration.
local programs = { television = "tv" }

local function enable(name, code)
    -- These two have no program: `ghostty` checks its terminal itself.
    local program = programs[name] or name
    if name == "command-not-found" or name == "ghostty" or select(2, host.call("program", program)) then
        loader().enable(name, code)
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
    if host.plugins[1] then
        loader().load_all()
    end
end
