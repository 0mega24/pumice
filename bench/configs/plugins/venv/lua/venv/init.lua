-- Puts the `.venv` of a folder on PATH.
local base

local function enter()
    base = base or psh.env.PATH
    local bin = psh.var.PWD .. "/.venv/bin"
    local found = io.open(bin .. "/activate")
    if found then
        found:close()
    end
    psh.env.PATH = found and bin .. ":" .. base or base
end

psh.command("venv", enter, { desc = "use the .venv of this folder" })
psh.complete("venv", { files = false, flags = { { long = "help", desc = "Show the help" } } })
psh.hook("cd", enter)
