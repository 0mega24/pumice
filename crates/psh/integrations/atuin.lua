-- The history goes to atuin; Ctrl-R is its search.
local function quote(text)
    return "'" .. text:gsub("'", "'\\''") .. "'"
end

local id
psh.hook("pre_exec", function(command)
    id = select(2, psh.run("command atuin history start -- " .. quote(command))):gsub("%s+$", "")
end)

psh.hook("post_exec", function(_, code, seconds)
    local nanoseconds = math.floor(seconds * 1e9)
    -- In the background, with no job of the shell and no hold on the output.
    psh.run(("(command atuin history end --exit %d --duration %d %s >/dev/null 2>&1 </dev/null &)"):format(
        code, nanoseconds, quote(id)))
end)

-- Its terminal screen is on standard output; the choice is on standard error.
psh.bind("ctrl-r", function(line)
    local status, _, err = psh.run("command atuin search -i -- " .. quote(line) .. " >/dev/tty")
    err = err:gsub("\n$", "")
    return status == 0 and err ~= "" and err or nil
end)
