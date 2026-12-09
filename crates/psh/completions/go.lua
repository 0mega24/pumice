-- The spec of `go`: the subcommands, `go mod`, the names of `go env` and the tools of `go tool`. Every go
-- call gets GOTOOLCHAIN=local, so that a Tab never downloads a toolchain.

-- The packages of the folder, for the commands that build or run them.
local everything = { "./...", "All the packages below the folder" }

-- The names of `go env` with their values as descriptions, from `go env -json`.
local function variables()
    local _, out = psh.run("GOTOOLCHAIN=local go env -json")
    local ok, data = pcall(psh.json, out)
    local found = {}
    if ok then
        for name, value in pairs(data) do
            found[#found + 1] = { name, tostring(value) }
        end
    end
    table.sort(found, function(a, b) return a[1] < b[1] end)
    return found, false
end

local subcommands = {
    build = { desc = "Compile the packages", args = { everything } },
    env = { desc = "Print the environment", args = variables, files = false },
    fmt = { desc = "Format the code" },
    get = { desc = "Add a dependency" },
    install = { desc = "Install the commands", args = { everything } },
    mod = {
        desc = "Manage the module",
        files = false,
        subcommands = {
            download = { desc = "Download the modules" },
            init = { desc = "Make a go.mod" },
            tidy = { desc = "Add the missing and drop the unused modules" },
            why = { desc = "Explain why a package is needed" },
        },
    },
    run = { desc = "Run a program", args = { everything } },
    test = { desc = "Run the tests", args = { everything } },
    tool = { desc = "Run a tool", args = psh.args.from("GOTOOLCHAIN=local go tool"), files = false },
    vet = { desc = "Report suspicious code", args = { everything } },
}

return {
    files = false,
    subcommands = subcommands,
}
