-- `serve [PORT]` serves the current folder over HTTP.
psh.command("serve", function(args)
    local port = math.tointeger(tonumber(args[1] or "8000"))
    if not port then
        io.stderr:write("serve: a port expected\n")
        return 2
    end
    return (psh.run("command python3 -m http.server " .. port))
end, { desc = "serve this folder over HTTP" })

psh.complete("serve", { files = false, args = { { "8000", "default" }, { "8080", "proxy" } } })

psh.hook("pre_exec", function(line)
    psh.env.SERVE_LAST = line
end)
