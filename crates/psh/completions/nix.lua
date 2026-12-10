-- The spec of `nix`: nix completes itself with `NIX_GET_COMPLETIONS=<n> nix ARGS...`, where n is the argv
-- index of the word at the cursor (`nix` is 0). Checked with nix 2.35: the output is a first line `normal`,
-- `attrs` or `filenames`, then `value<TAB>description` lines. Only `filenames` lists file names.

-- `--offline` stops nix from downloading a flake to complete its outputs, so it stays fast; it takes
-- argv index 1, so the word at the cursor is one further on.
local function args(words, current)
    local argv = { "NIX_GET_COMPLETIONS=" .. (#words + 1), "nix", "--offline" }
    for at = 2, #words do
        argv[#argv + 1] = psh.quote(words[at])
    end
    argv[#argv + 1] = psh.quote(current)
    local found = psh.args.from(table.concat(argv, " "))()
    local kind = table.remove(found, 1)
    if not kind then
        return found
    end
    -- A flake reference start (`.#`, `github:x/y#`) has an empty attribute; the names after it follow.
    for at = #found, 1, -1 do
        if found[at][1]:sub(-1) == "#" then
            table.remove(found, at)
        end
    end
    return found, kind[1] == "filenames"
end

return { args = args }
