-- The spec of npm, pnpm, yarn and bun: their subcommands, the scripts and the dependencies of the
-- `package.json` of the folder or of the nearest folder above it. The file is read as text, never run.

local command = ...

-- The `package.json` of the nearest folder that has one, as a table; nil when none is or it is no JSON.
local function manifest()
    local dir = psh.var.PWD or "."
    repeat
        local file = io.open(dir .. "/package.json")
        if file then
            local text = file:read("a")
            file:close()
            local ok, data = pcall(psh.json, text)
            return ok and data or nil
        end
        dir = dir:match("^(.*)/")
    until not dir
end

-- The keys of the object fields `fields` of the manifest, sorted, with the value as description. A
-- value is cut to 60 bytes, so a long script fits the menu.
local function entries(fields)
    local data = manifest() or {}
    local found = {}
    for _, field in ipairs(fields) do
        if type(data[field]) == "table" then
            for name, value in pairs(data[field]) do
                found[#found + 1] = { name, tostring(value):sub(1, 60) }
            end
        end
    end
    table.sort(found, function(a, b) return a[1] < b[1] end)
    return found
end

local function scripts()
    return entries({ "scripts" }), false
end

local function dependencies()
    return entries({ "dependencies", "devDependencies" }), false
end

-- A subcommand that takes `args` and no file names.
local function with_args(desc, args)
    return { desc = desc, args = args, files = false }
end

-- pnpm and bun take the same common subcommands.
local short = {
    files = false,
    args = scripts,
    subcommands = {
        install = { desc = "Install the packages" },
        add = { desc = "Add a dependency" },
        remove = with_args("Remove a dependency", dependencies),
        update = with_args("Update a dependency", dependencies),
        run = with_args("Run a script", scripts),
    },
}

local specs = {
    pnpm = short,
    bun = short,
    npm = {
        files = false,
        subcommands = {
            install = { desc = "Install the packages" },
            ci = { desc = "Install from the lock file" },
            uninstall = with_args("Remove a dependency", dependencies),
            update = with_args("Update a dependency", dependencies),
            run = with_args("Run a script", scripts),
            test = { desc = "Run the test script" },
            exec = { desc = "Run a package binary" },
        },
    },
    yarn = {
        files = false,
        args = scripts,
        subcommands = {
            install = { desc = "Install the packages" },
            add = { desc = "Add a dependency" },
            remove = with_args("Remove a dependency", dependencies),
            upgrade = with_args("Upgrade a dependency", dependencies),
            run = with_args("Run a script", scripts),
        },
    },
}

return specs[command]
