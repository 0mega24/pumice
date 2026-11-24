-- A command with no spec gets its matches from `carapace COMMAND export COMMAND WORDS... CURRENT`; with
-- none, the files come as before. One run for each Tab.
local function quote(text)
    return "'" .. text:gsub("'", "'\\''") .. "'"
end

psh.complete("*", function(words, current)
    local argv = { "carapace", quote(words[1]), "export" }
    for _, word in ipairs(words) do
        argv[#argv + 1] = quote(word)
    end
    argv[#argv + 1] = quote(current)
    -- The JSON is one line, with no raw tab, so `from` gives it whole as the word of its first line.
    local lines = psh.args.from(table.concat(argv, " "))()
    local ok, json = pcall(psh.json, lines[1] and lines[1][1] or "")
    local args = {}
    for _, item in ipairs(ok and json.values or {}) do
        if item.value:sub(1, #current) == current then
            args[#args + 1] = { item.value, item.description }
        end
    end
    return #args > 0 and { args = args, files = false } or nil
end)
