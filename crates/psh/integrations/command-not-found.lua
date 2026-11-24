-- After "not found": the packages of `pkgfile`, else the attribute of `nix-locate`, else nothing.
local function quote(text)
    return "'" .. text:gsub("'", "'\\''") .. "'"
end

psh.hook("not_found", function(name)
    local _, out = psh.run("command pkgfile -b -- " .. quote(name) .. " 2>/dev/null")
    for package in out:gmatch("[^\n]+") do
        io.stderr:write(name, " is in ", package, "\n")
    end
    if out == "" then
        _, out = psh.run("command nix-locate --minimal --at-root --whole-name " .. quote("/bin/" .. name) .. " 2>/dev/null")
        local attr = out:match("[^\n]+")
        if attr then
            io.stderr:write(name, ": nix shell nixpkgs#", (attr:gsub("%.out$", "")), "\n")
        end
    end
end)
