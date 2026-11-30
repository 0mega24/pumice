-- Reports a command that ran for a long time.
local last = 0

psh.hook("post_exec", function(_, _, seconds)
    last = seconds
    if seconds > 10 then
        io.stderr:write(string.format("took %.1f s\n", seconds))
    end
end)

psh.command("took", function()
    print(string.format("%.3f", last))
end, { desc = "the seconds of the last command" })

psh.complete("took", { files = false })
