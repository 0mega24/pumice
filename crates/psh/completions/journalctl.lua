-- The units come from `systemctl` at each Tab, as in systemctl.lua; the first column is the word.
local list = "list-units --all --plain --no-legend --no-pager --full 2>/dev/null"
    .. " | sed -E 's/^([^ ]+) +[^ ]+ +[^ ]+ +[^ ]+ */\\1\\t/'"
local units = psh.args.from("systemctl " .. list)
local user_units = psh.args.from("systemctl --user " .. list)

return {
    files = false,
    flags = {
        { short = "u", long = "unit", desc = "A system unit", arg = units, files = false },
        { long = "user-unit", desc = "A user unit", arg = user_units, files = false },
        { short = "b", long = "boot", desc = "This boot" },
        { short = "f", long = "follow", desc = "Follow the new lines" },
        { short = "e", long = "pager-end", desc = "Go to the end" },
        { short = "k", long = "dmesg", desc = "The kernel messages" },
        { short = "n", long = "lines", desc = "The number of lines", arg = {}, files = false },
        {
            short = "p",
            long = "priority",
            desc = "The priority",
            arg = { "emerg", "alert", "crit", "err", "warning", "notice", "info", "debug" },
            files = false,
        },
        { long = "since", desc = "From this time", arg = {}, files = false },
        { long = "until", desc = "Up to this time", arg = {}, files = false },
        {
            short = "o",
            long = "output",
            desc = "The format",
            arg = {
                "short", "short-iso", "short-precise", "short-monotonic", "verbose", "export",
                "json", "json-pretty", "cat",
            },
            files = false,
        },
        { long = "no-pager", desc = "Use no pager" },
    },
}
