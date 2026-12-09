-- The spec of a cobra tool: `<tool> __complete WORDS... CURRENT` gives `word<TAB>description` lines and
-- a last line `:<directive>`. The tool does the work, so the spec has no flags and no subcommands.

local command = ...

-- One word as shell text; a word of the line is quoted, never run.
local function quote(text)
    return "'" .. text:gsub("'", "'\\''") .. "'"
end

-- The matches for `current`. Directive bit 4 means no file names; bit 1 is an error, no matches.
local function args(words, current)
    local argv = { quote(command), "__complete" }
    for at = 2, #words do
        argv[#argv + 1] = quote(words[at])
    end
    argv[#argv + 1] = quote(current)
    local found = psh.args.from(table.concat(argv, " "))()
    local last = found[#found]
    if not last or not last[1]:find("^:%d+$") then
        return found
    end
    table.remove(found)
    local directive = tonumber(last[1]:sub(2))
    if directive & 1 ~= 0 then
        return {}, false
    end
    return found, directive & 4 == 0
end

return { args = args }
