-- `mark NAME` keeps the current folder; `mark` lists them.
local marks = {}

psh.command("mark", function(args)
    if args[1] then
        marks[args[1]] = psh.var.PWD
    else
        for name, dir in pairs(marks) do
            print(name, dir)
        end
    end
end, { desc = "keep a folder under a name" })

psh.complete("mark", { files = false, args = function()
    local names = {}
    for name, dir in pairs(marks) do
        names[#names + 1] = { name, dir }
    end
    return names
end })

psh.hook("cd", function()
    psh.env.MARK_LAST = psh.var.PWD
end)
