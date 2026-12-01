-- The variables of `mise env --json` are set at load, after `cd` and after a `mise` command, not at each
-- prompt. The shims of mise on `PATH` cost nothing at all; use them when this is too slow.
-- The value of a variable before mise first changed it: false when it was not set.
local before = {}

local function set_env(out, status, err)
    io.stderr:write(err)
    if status ~= 0 then
        return
    end
    local set = out ~= "" and psh.json(out) or {}
    for name, value in pairs(set) do
        if before[name] == nil then
            before[name] = psh.env[name] or false
        end
        psh.env[name] = value
    end
    for name, old in pairs(before) do
        if set[name] == nil then
            psh.env[name] = old or nil
            before[name] = nil
        end
    end
end

local function apply()
    psh.async({ "mise", "env", "--json" }, set_env)
end

psh.hook("cd", apply)
psh.hook("post_exec", function(command)
    if (command .. " "):match("^%s*mise%s") then
        apply()
    end
end)
apply()
