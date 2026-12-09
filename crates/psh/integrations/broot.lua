-- `br` runs broot and then the command that broot writes for the choice, such as a `cd`.
psh.command("br", function(args)
    local file = os.tmpname()
    local words = {}
    for n, arg in ipairs(args) do
        words[n] = psh.quote(arg)
    end
    psh.run("command broot --outcmd " .. psh.quote(file) .. " " .. table.concat(words, " ") .. " >/dev/tty 2>&1")
    local code = assert(io.open(file)):read("a")
    os.remove(file)
    if code == "" then
        return 0
    end
    local status, out, err = psh.run(code)
    io.write(out)
    io.stderr:write(err)
    return status
end, { desc = "run broot and do the command it gives" })
