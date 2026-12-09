-- The apps come from the local install and from the cache of the remotes; no network.
local function quote(word)
    return "'" .. (word:gsub("'", "'\\''")) .. "'"
end

local apps = psh.args.from("flatpak list --app --columns=application,name")
local running = psh.args.from("flatpak ps --columns=application")
local remotes = psh.args.from("flatpak remotes --columns=name")

-- `install [REMOTE] REF`: the apps of the remote that is named before, else the remote names.
local function install(words)
    for at = 3, #words do
        if words[at]:sub(1, 1) ~= "-" then
            local command = "flatpak remote-ls --app --cached --columns=application,name "
            return psh.args.from(command .. quote(words[at]))(words)
        end
    end
    return remotes(words)
end

local function leaf(desc, args)
    return { desc = desc, args = args, files = false }
end

return {
    files = false,
    subcommands = {
        install = leaf("Install an app", install),
        uninstall = leaf("Remove an app", apps),
        update = leaf("Update an app", apps),
        run = leaf("Run an app", apps),
        list = leaf("List the installed apps"),
        info = leaf("Show an app", apps),
        search = leaf("Search the remotes"),
        remotes = leaf("List the remotes"),
        ["remote-add"] = leaf("Add a remote"),
        ["remote-delete"] = leaf("Remove a remote", remotes),
        kill = leaf("Stop a running app", running),
        ps = leaf("List the running apps"),
        override = leaf("Set the permissions of an app", apps),
    },
}
