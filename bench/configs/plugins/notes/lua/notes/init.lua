-- `note TEXT` appends a line to the notes file.
local path = psh.var.HOME .. "/notes.txt"

psh.command("note", function(args)
    local file = assert(io.open(path, "a"))
    file:write(table.concat(args, " "), "\n")
    file:close()
end, { desc = "append a note" })

psh.complete("note", {
    files = false,
    flags = {
        { short = "l", long = "list", desc = "List the notes" },
        { short = "t", long = "tag", desc = "Tag the note", arg = { "todo", "idea", "bug" } },
    },
})

psh.hook("exit", function()
    os.remove(path .. ".tmp")
end)
