-- The devices that the daemon knows, read at each Tab: the MAC is the word, the name the description.
-- `--timeout 1` is needed: without bluetoothd the call waits forever.
local function known()
    local _, out = psh.run("bluetoothctl --timeout 1 devices 2>/dev/null")
    local found = {}
    for line in (out or ""):gmatch("[^\n]+") do
        local mac, name = line:match("^Device (%S+) (.*)$")
        if mac then
            found[#found + 1] = { mac, name }
        end
    end
    return found
end

local on_off = { "on", "off" }

local function device(desc)
    return { desc = desc, args = known, files = false }
end

local function switch(desc)
    return { desc = desc, args = on_off, files = false }
end

return {
    files = false,
    subcommands = {
        agent = switch("The pairing agent"),
        connect = device("Connect a device"),
        devices = { desc = "List the devices", files = false },
        discoverable = switch("Let others find the adapter"),
        disconnect = device("Disconnect a device"),
        info = device("Show a device"),
        pair = device("Pair a device"),
        pairable = switch("Accept pairing"),
        ["paired-devices"] = { desc = "List the paired devices", files = false },
        power = switch("Power the adapter"),
        remove = device("Forget a device"),
        scan = switch("Scan for devices"),
        trust = device("Trust a device"),
        untrust = device("Untrust a device"),
    },
}
