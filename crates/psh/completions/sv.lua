-- The services are the folders of the service folder, read at each Tab: `$SVDIR` when it is set, else
-- the first usual folder that exists. No `sv` runs, so no service changes.
local services = psh.args.from(
    'd=${SVDIR:-}; [ -n "$d" ] || for d in /var/service /run/runit/service /etc/service; do'
        .. ' [ -d "$d" ] && break; done; ls -1 "$d" 2>/dev/null'
)

local function service(desc)
    return { desc = desc, args = services, files = false }
end

return {
    files = false,
    subcommands = {
        check = service("Wait until it is up"),
        down = service("Stop, and keep it stopped"),
        exit = service("Exit when it stops"),
        ["force-reload"] = service("Like reload, forced"),
        ["force-restart"] = service("Like restart, forced"),
        ["force-shutdown"] = service("Like shutdown, forced"),
        ["force-stop"] = service("Like stop, forced"),
        hup = service("Send HUP"),
        kill = service("Send KILL"),
        once = service("Start once, no restart"),
        reload = service("Send HUP to reload"),
        restart = service("Stop and start"),
        shutdown = service("Exit after stop"),
        start = service("Start"),
        status = service("Show the state"),
        stop = service("Stop"),
        term = service("Send TERM"),
        up = service("Start, and restart when it stops"),
    },
}
