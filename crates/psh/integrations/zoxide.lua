-- `cd` adds the folder; `z` and `zi` go to the folder that `zoxide query` gives.
local function quote(text)
    return "'" .. text:gsub("'", "'\\''") .. "'"
end

-- Runs `code` and shows its error output. The status of it.
local function run(code)
    local status, out, err = psh.run(code)
    io.stderr:write(err)
    return status, out
end

psh.hook("cd", function()
    psh.run('zoxide add -- "$PWD"')
end)

local function go(interactive)
    return function(args)
        local words = {}
        for n, arg in ipairs(args) do
            words[n] = quote(arg)
        end
        if #args == 0 and not interactive then
            return (run("cd ~"))
        elseif #args == 1 and not interactive and psh.run("test -d " .. words[1]) == 0 then
            return (run("cd -- " .. words[1]))
        end
        local query = "zoxide query " .. (interactive and "-i " or "") .. "-- "
        local status, out = run(query .. table.concat(words, " "))
        return status == 0 and (run("cd -- " .. quote((out:gsub("\n$", ""))))) or status
    end
end

psh.command("z", go(false), { desc = "jump to a folder that zoxide knows" })
psh.command("zi", go(true), { desc = "choose a folder that zoxide knows" })
