-- `y` runs yazi and goes to the folder that it leaves in its cwd file, when that is another folder.
local function quote(text)
    return "'" .. text:gsub("'", "'\\''") .. "'"
end

psh.command("y", function(args)
    local file = os.tmpname()
    local words = {}
    for n, arg in ipairs(args) do
        words[n] = quote(arg)
    end
    psh.run("command yazi " .. table.concat(words, " ") .. " --cwd-file=" .. quote(file) .. " >/dev/tty 2>&1")
    local dir = assert(io.open(file)):read("a"):gsub("\n$", "")
    os.remove(file)
    if dir == "" or dir == psh.env.PWD then
        return 0
    end
    local status, _, err = psh.run("command cd -- " .. quote(dir))
    io.stderr:write(err)
    return status
end, { desc = "run yazi and go to the folder it leaves" })
