-- The units and unit files come from `systemctl` at each Tab, so a new unit shows at once. A `--user`
-- word lists the units of the user's manager.
local function listing(command)
    local system = psh.args.from("systemctl " .. command)
    local user = psh.args.from("systemctl --user " .. command)
    return function(words)
        for _, word in ipairs(words) do
            if word == "--user" then
                return user(words)
            end
        end
        return system(words)
    end
end

local units = listing(
    "list-units --all --plain --no-legend --no-pager --full 2>/dev/null"
        .. " | sed -E 's/^([^ ]+) +[^ ]+ +[^ ]+ +[^ ]+ */\\1\\t/'"
)
local unit_files = listing(
    "list-unit-files --plain --no-legend --no-pager 2>/dev/null"
        .. " | sed -E 's/^([^ ]+) +([^ ]+).*/\\1\\t\\2/'"
)

return {
    files = false,
    flags = {
        { long = "user", desc = "The user's manager" },
        { long = "system", desc = "The system manager" },
        { long = "now", desc = "Also start or stop now" },
        { short = "a", desc = "All units" },
        { short = "t", desc = "The unit types", arg = {}, files = false },
        { short = "q", desc = "Quiet" },
    },
    subcommands = {
        cat = { desc = "Show the unit files", args = units, files = false },
        edit = { desc = "Edit a unit", args = units, files = false },
        ["daemon-reload"] = { desc = "Reload the manager's files", files = false },
        disable = { desc = "Stop starting at boot", args = unit_files, files = false },
        enable = { desc = "Start at boot", args = unit_files, files = false },
        ["is-active"] = { desc = "Check if running", args = units, files = false },
        ["is-enabled"] = { desc = "Check if enabled", args = unit_files, files = false },
        ["list-unit-files"] = { desc = "List the unit files", files = false },
        ["list-units"] = { desc = "List the units", files = false },
        mask = { desc = "Block starting", args = unit_files, files = false },
        poweroff = { desc = "Power off", files = false },
        reboot = { desc = "Reboot", files = false },
        reload = { desc = "Reload a unit", args = units, files = false },
        restart = { desc = "Stop and start a unit", args = units, files = false },
        show = { desc = "Show the properties", args = units, files = false },
        start = { desc = "Start a unit", args = units, files = false },
        status = { desc = "Show the state", args = units, files = false },
        stop = { desc = "Stop a unit", args = units, files = false },
        suspend = { desc = "Suspend", files = false },
        unmask = { desc = "Allow starting", args = unit_files, files = false },
    },
}
