-- The spec of `rustup`: the subcommands, the installed toolchains, the targets and the components. The
-- lists come from rustup's local files, so a Tab does not use the network.

-- The first word of each line of the output of `code`. With `missing`, a line that says `(installed)` is
-- left out; the rest of a line is no part of the name.
local function names(code, missing)
    local _, out = psh.run(code)
    local found = {}
    for line in out:gmatch("[^\n]+") do
        local name = line:match("^%S+")
        if name and not (missing and line:find("(installed)", 1, true)) then
            found[#found + 1] = { name }
        end
    end
    return found, false
end

-- The installed toolchains; the text in the parentheses after a name (`default`) is its description.
local function toolchains()
    local _, out = psh.run("rustup toolchain list")
    local found = {}
    for line in out:gmatch("[^\n]+") do
        local name, rest = line:match("^(%S+)%s*(.*)$")
        if name then
            found[#found + 1] = { name, rest:match("%((.-)%)") }
        end
    end
    return found, false
end

local function leaf(desc, args)
    return { desc = desc, args = args, files = false }
end

return {
    files = false,
    subcommands = {
        show = { desc = "Show the installed toolchains" },
        update = { desc = "Update the toolchains" },
        default = leaf("Set the default toolchain", toolchains),
        toolchain = {
            desc = "Manage the toolchains",
            files = false,
            subcommands = {
                install = { desc = "Install a toolchain" },
                uninstall = leaf("Remove a toolchain", toolchains),
            },
        },
        target = {
            desc = "Manage the targets",
            files = false,
            subcommands = {
                add = leaf("Add a target", function() return names("rustup target list", true) end),
                remove = leaf("Remove a target", function() return names("rustup target list --installed") end),
            },
        },
        component = {
            desc = "Manage the components",
            files = false,
            subcommands = {
                add = leaf("Add a component", function() return names("rustup component list", true) end),
                remove = leaf("Remove a component", function() return names("rustup component list --installed") end),
            },
        },
        run = leaf("Run a command with a toolchain", toolchains),
    },
}
