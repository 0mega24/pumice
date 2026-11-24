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
    psh.run('command zoxide add -- "$PWD"')
end)

local function go(interactive)
    return function(args)
        local words = {}
        for n, arg in ipairs(args) do
            words[n] = quote(arg)
        end
        local query = "command zoxide query " .. (interactive and "-i " or '--exclude "$PWD" ') .. "-- "
        if not interactive then
            if #args == 0 then
                return (run("command cd ~"))
            elseif #args == 1 and args[1] == "-" then
                return (run("command cd -"))
            elseif #args == 1 and psh.run("command test -d " .. words[1]) == 0 then
                return (run("command cd -- " .. words[1]))
            end
        end
        local status, out = run(query .. table.concat(words, " "))
        return status == 0 and (run("command cd -- " .. quote((out:gsub("\n$", ""))))) or status
    end
end

psh.command("z", go(false), { desc = "jump to a folder that zoxide knows" })
psh.command("zi", go(true), { desc = "choose a folder that zoxide knows" })
