-- The history goes to mcfly; Ctrl-R is its search. Its choice goes in the buffer, and Enter runs it.
local function quote(text)
    return "'" .. text:gsub("'", "'\\''") .. "'"
end

-- mcfly reads the last line of this file as the command that `add` records. shortcut: the file
-- stays in the temporary folder after the shell ends, as in the bash script of mcfly.
local history = os.tmpname()
psh.env.MCFLY_HISTORY = history

local random = assert(io.open("/dev/urandom", "rb"))
psh.env.MCFLY_SESSION_ID = random:read(12):gsub(".", function(byte)
    return ("%02x"):format(byte:byte())
end)
random:close()

psh.hook("pre_exec", function(command)
    local file = assert(io.open(history, "a"))
    file:write(command, "\n")
    file:close()
end)

psh.hook("post_exec", function(_, code)
    psh.run(("command mcfly add --exit %d"):format(code))
end)

psh.bind("ctrl-r", function(line)
    local file = os.tmpname()
    -- Its screen is on the terminal; the file has the mode line and the command line.
    psh.run("command mcfly search -o " .. quote(file) .. " -- " .. quote(line) .. " >/dev/tty 2>&1")
    local text = assert(io.open(file)):read("a")
    os.remove(file)
    local command = text:match("^mode %S+\ncommand ([^\n]*)")
    if command then
        return command, #command
    end
end)
