-- The names come from the local cache and from dpkg; no network and no `apt update`.
local function quote(word)
    return "'" .. (word:gsub("'", "'\\''")) .. "'"
end

local installed = psh.args.from("dpkg-query -W -f '${binary:Package}\\n'")

local function available(words, current)
    return psh.args.from("apt-cache --no-generate pkgnames " .. quote(current))(words)
end

local function leaf(desc, args)
    return { desc = desc, args = args, files = false }
end

return {
    files = false,
    subcommands = {
        install = leaf("Install packages", available),
        remove = leaf("Remove packages", installed),
        purge = leaf("Remove packages and their config", installed),
        reinstall = leaf("Reinstall packages", installed),
        autoremove = leaf("Remove the unused dependencies"),
        update = leaf("Refresh the package lists"),
        upgrade = leaf("Upgrade the packages"),
        ["full-upgrade"] = leaf("Upgrade and remove what is needed"),
        search = leaf("Search the packages"),
        show = leaf("Show a package", available),
        list = leaf("List the packages"),
        policy = leaf("Show the versions of a package", available),
        depends = leaf("Show the dependencies", available),
        rdepends = leaf("Show the reverse dependencies", available),
    },
}
