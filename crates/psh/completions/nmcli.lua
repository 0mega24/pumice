-- The lines of a terse (`-t`) list, read at each Tab: the first field is the word and the second the
-- description. A `\:` in a field is a colon, so the field ends at the last colon that is not escaped.
local function terse(command)
    local _, out = psh.run(command .. " 2>/dev/null")
    local found = {}
    for line in (out or ""):gmatch("[^\n]+") do
        local name, desc = line:match("^(.-[^\\]):([^:]*)$")
        if name then
            found[#found + 1] = { (name:gsub("\\:", ":")), desc }
        end
    end
    return found
end

local function from(command)
    return function()
        return terse(command)
    end
end

local connections = from("nmcli -t -f NAME,TYPE connection show")
local devices = from("nmcli -t -f DEVICE,TYPE device")
local ssids = from("nmcli -t -f SSID,SIGNAL device wifi list --rescan no")

local function command(desc, args)
    return { desc = desc, args = args, files = false }
end

-- `c`, `con`, `d` and `dev` are the short forms of the objects.
local connection_object = {
    desc = "Connections",
    files = false,
    subcommands = {
        delete = command("Delete a connection", connections),
        down = command("Deactivate a connection", connections),
        modify = command("Change a connection", connections),
        show = command("Show a connection", connections),
        up = command("Activate a connection", connections),
    },
}

local device_object = {
    desc = "Devices",
    files = false,
    subcommands = {
        connect = command("Connect a device", devices),
        disconnect = command("Disconnect a device", devices),
        reapply = command("Reapply the settings", devices),
        show = command("Show a device", devices),
        wifi = {
            desc = "Wi-Fi devices",
            files = false,
            subcommands = { connect = command("Connect to a network", ssids) },
        },
    },
}

return {
    files = false,
    subcommands = {
        c = connection_object,
        con = connection_object,
        connection = connection_object,
        d = device_object,
        dev = device_object,
        device = device_object,
        general = { desc = "The general state", files = false },
        networking = { desc = "The networking state", files = false },
        radio = { desc = "The radio switches", files = false },
    },
}
