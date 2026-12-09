-- `fnm env --json` gives the variables of fnm, not `PATH`: the Node of fnm comes first on `PATH`, as
-- `eval "$(fnm env)"` does. Each shell has its own multishell folder, so this runs once at load.
local function env(out, status, err)
    io.stderr:write(err)
    if status ~= 0 then
        return
    end
    local set = psh.json(out)
    for name, value in pairs(set) do
        psh.env[name] = value
    end
    -- An old fnm gives no multishell folder.
    if set.FNM_MULTISHELL_PATH then
        psh.env.PATH = set.FNM_MULTISHELL_PATH .. "/bin:" .. psh.env.PATH
    end
end

-- A folder with a version file gets its Node, as `fnm env --use-on-cd` does in other shells.
local function has(path)
    local file = io.open(path)
    if file then
        file:close()
    end
    return file ~= nil
end

psh.async({ "fnm", "env", "--json" }, env)
psh.hook("cd", function(_, new)
    if has(new .. "/.node-version") or has(new .. "/.nvmrc") then
        psh.async({ "fnm", "use", "--silent-if-unchanged" }, function(_, _, err)
            io.stderr:write(err)
        end)
    end
end)
