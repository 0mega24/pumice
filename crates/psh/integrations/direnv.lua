-- At each prompt, the variables that `direnv export json` gives are set, before the next command; a
-- null one is unset.
local function apply(out, _, err)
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
end

psh.hook("prompt", function()
    psh.async({ "direnv", "export", "json" }, apply)
end)
