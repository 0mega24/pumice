-- At each prompt, the variables that `direnv export json` gives are set; a null one is unset.
psh.hook("prompt", function()
    local _, out, err = psh.run("command direnv export json")
    io.stderr:write(err)
    if out ~= "" then
        local set, unset = psh.json(out)
        for name, value in pairs(set) do
            psh.env[name] = value
        end
        for _, name in ipairs(unset) do
            psh.env[name] = nil
        end
    end
end)
