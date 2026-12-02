-- The targets of the Makefile in the folder (or the one that `-f` names); `## text` after the rule
-- is the description. The file is read as text, never run.
local function targets(words)
    local found = {}
    local names = { "GNUmakefile", "makefile", "Makefile" }
    local named = psh.args.flag(words, "f", "file")
    if named then
        names = { named }
    end
    for _, name in ipairs(names) do
        local file = io.open(name)
        if file then
            for line in file:lines() do
                local names, rest = line:match("^([%w_][^:=#$%%]*):(.*)$")
                if names and not rest:find("^:?:?=") then
                    for target in names:gmatch("%S+") do
                        found[#found + 1] = { target, rest:match("##%s*(.*)$") }
                    end
                end
            end
            file:close()
            break
        end
    end
    return found
end

return {
    files = false,
    args = targets,
    flags = {
        { short = "B", long = "always-make", desc = "Make all targets" },
        { short = "C", long = "directory", desc = "Change the folder first", arg = {} },
        { short = "f", long = "file", desc = "Read this makefile", arg = {} },
        { short = "i", long = "ignore-errors", desc = "Ignore errors of recipes" },
        { short = "j", long = "jobs", desc = "Run jobs in parallel" },
        { short = "k", long = "keep-going", desc = "Go on after an error" },
        { short = "n", long = "dry-run", desc = "Print the recipes, run none" },
        { short = "q", long = "question", desc = "Only give the status" },
        { short = "s", long = "silent", desc = "Do not print the recipes" },
        { short = "t", long = "touch", desc = "Touch the targets" },
        { long = "help", desc = "Show the help" },
        { long = "version", desc = "Show the version" },
    },
}
