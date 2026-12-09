-- The operation is the upper-case letter of the first flag word that has one (`-Syu` is `-S`).
local long_ops = {
    ["--sync"] = "S",
    ["--remove"] = "R",
    ["--query"] = "Q",
    ["--upgrade"] = "U",
    ["--files"] = "F",
    ["--database"] = "D",
    ["--deptest"] = "T",
}

local function operation(words)
    for at = 2, #words do
        local word = words[at]
        if long_ops[word] then
            return long_ops[word]
        end
        if word:find("^%-[^-]") and word:find("%u") then
            return word:match("%u")
        end
    end
end

-- Whether a flag word `-letters` (one word, several letters) has `letter`, or the long `--name` came.
local function has(words, letter, long)
    for _, word in ipairs(words) do
        if word == "--" .. long or (word:find("^%-[^-]") and word:find(letter, 1, true)) then
            return true
        end
    end
    return false
end

-- The packages of the local database and the files that `-U` takes; no network and no refresh.
local sync = psh.args.from("pacman -Sl | sed 's/^\\([^ ]*\\) \\([^ ]*\\) \\([^ ]*\\).*/\\2\\t\\1 \\3/'")
local groups = psh.args.from("pacman -Sgq")
local installed = psh.args.from("pacman -Q | sed 's/ /\\t/'")

local function quote(word)
    return "'" .. (word:gsub("'", "'\\''")) .. "'"
end

local function packages(words, current)
    local which = operation(words)
    if which == "S" then
        return has(words, "g", "groups") and groups(words) or sync(words)
    elseif which == "R" or which == "Q" then
        return installed(words)
    elseif which == "U" then
        return psh.args.from("ls -1d -- " .. quote(current) .. "*.pkg.tar*")(words)
    end
end

-- A flag that the operation `letter` takes, shown only for it.
local function on(letter, flag)
    flag.condition = function(words)
        return operation(words) == letter
    end
    return flag
end

return {
    files = false,
    args = packages,
    flags = {
        { short = "S", long = "sync", desc = "Install or update packages" },
        { short = "R", long = "remove", desc = "Remove packages" },
        { short = "Q", long = "query", desc = "Query the installed packages" },
        { short = "U", long = "upgrade", desc = "Install package files" },
        { short = "F", long = "files", desc = "Query the files of packages" },
        { short = "D", long = "database", desc = "Change the database" },
        { short = "T", long = "deptest", desc = "Check the dependencies" },
        { short = "V", long = "version", desc = "Show the version" },
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Verbose" },
        { short = "b", long = "dbpath", desc = "The database folder", arg = {} },
        on("S", { short = "y", long = "refresh", desc = "Refresh the database: needs the network" }),
        on("S", { short = "u", long = "sysupgrade", desc = "Upgrade the packages" }),
        on("S", { short = "s", long = "search", desc = "Search the packages" }),
        on("S", { short = "i", long = "info", desc = "Show the information" }),
        on("S", { short = "l", long = "list", desc = "List the packages of a repo" }),
        on("S", { short = "g", long = "groups", desc = "Show the groups" }),
        on("S", { short = "c", long = "clean", desc = "Clean the cache" }),
        on("S", { long = "needed", desc = "Skip the installed packages" }),
        on("S", { long = "noconfirm", desc = "No questions" }),
        on("R", { short = "n", long = "nosave", desc = "Remove the config files too" }),
        on("R", { short = "s", long = "recursive", desc = "Remove the dependencies too" }),
        on("R", { short = "c", long = "cascade", desc = "Remove what needs the package" }),
        on("Q", { short = "i", long = "info", desc = "Show the information" }),
        on("Q", { short = "l", long = "list", desc = "List the files" }),
        on("Q", { short = "o", long = "owns", desc = "The package that owns a file", arg = {} }),
        on("Q", { short = "e", long = "explicit", desc = "Only the explicit packages" }),
        on("Q", { short = "d", long = "deps", desc = "Only the dependencies" }),
        on("Q", { short = "u", long = "upgrades", desc = "Packages with a new version" }),
    },
}
