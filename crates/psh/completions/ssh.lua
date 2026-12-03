local spec -- the table below; `target` reads its flags when it runs

-- The target of an old `ssh` command: the first word after `ssh` that no option takes.
local function target(cmd)
    local skip, seen = false, false
    for word in cmd:gmatch("%S+") do
        if skip then
            skip = false
        elseif not seen then
            seen = word == "ssh"
        elseif word:sub(1, 1) ~= "-" then
            return word
        elseif #word == 2 then
            for _, flag in ipairs(spec.flags) do
                skip = skip or (flag.short == word:sub(2) and flag.arg ~= nil)
            end
        end
    end
end

-- The hosts of `~/.ssh/config` (or the file that `-F` names), then the targets of the history, then
-- `~/.ssh/known_hosts`; a pattern, a comment and a name with a blank are not hosts.
local function hosts(words)
    local found, seen = {}, {}
    local function add(name)
        if name and not seen[name] then
            seen[name] = true
            found[#found + 1] = name
        end
    end
    local file = io.open(psh.args.flag(words, "F") or (psh.var.HOME or "") .. "/.ssh/config")
    if file then
        for line in file:lines() do
            local names = line:match("^%s*[Hh][Oo][Ss][Tt][%s=]+(.*)$")
            names = (names or ""):gsub('"([^"]*)"', function(name)
                return name:find("%s") and "" or name
            end)
            for name in names:gsub("%f[^%s\0]#.*$", ""):gmatch("%S+") do
                if not name:find("[*?!]") then
                    add(name)
                end
            end
        end
        file:close()
    end
    for _, cmd in ipairs(psh.history.search("ssh ", 500)) do
        local name = target(cmd)
        add(name)
        add(name and name:match("@(.+)$"))
    end
    file = io.open((psh.var.HOME or "") .. "/.ssh/known_hosts")
    if file then
        for line in file:lines() do
            local names = line:match("^([^%s@|#]%S*)")
            for name in (names or ""):gmatch("[^,]+") do
                add(name:match("^%[(.-)%]:%d+$") or name)
            end
        end
        file:close()
    end
    return found
end

spec = {
    files = false,
    args = hosts,
    flags = {
        { short = "4", desc = "IPv4 only" },
        { short = "6", desc = "IPv6 only" },
        { short = "A", desc = "Forward the agent" },
        { short = "C", desc = "Compress" },
        { short = "D", desc = "Dynamic port forward", arg = {}, files = false },
        { short = "F", desc = "Configuration file", arg = {} },
        { short = "J", desc = "Jump host", arg = hosts, files = false },
        { short = "L", desc = "Local port forward", arg = {}, files = false },
        { short = "N", desc = "Run no command" },
        { short = "R", desc = "Remote port forward", arg = {}, files = false },
        { short = "T", desc = "No terminal" },
        { short = "X", desc = "Forward X11" },
        { short = "f", desc = "Go to the background" },
        { short = "i", desc = "Identity file", arg = {} },
        { short = "l", desc = "Login name", arg = {}, files = false },
        { short = "o", desc = "Option", arg = {}, files = false },
        { short = "p", desc = "Port", arg = {}, files = false },
        { short = "q", desc = "Quiet" },
        { short = "t", desc = "Force a terminal" },
        { short = "v", desc = "Verbose" },
    },
}

return spec
