-- Completes a word with the specs of `psh.complete`.

local host = ...

-- The spec of the user for `command`, of a plugin or the one that ships in psh, loaded at its first use.
local function lookup(command)
    host.wake(command)
    local spec = host.specs[command]
    if spec == nil then
        spec = host.found[command]
    end
    if spec == nil then
        local chunk = host.spec(command)
        if not chunk then
            local _, source = host.call("spec", command)
            chunk = source and load(source, "=" .. command .. ".lua")
        end
        spec = chunk and chunk(command) or false
        host.found[command] = spec
    end
    return spec
end

-- The spec that `psh --update-completions` wrote for `command`, read at the first Tab for it.
local generated = {}
local function generated_spec(command)
    if generated[command] == nil then
        local _, source = host.call("generated", command)
        local chunk = source and load(source, "=generated/" .. command .. ".lua", "t", {})
        local ok, spec = pcall(chunk or function() end)
        generated[command] = ok and type(spec) == "table" and spec
    end
    return generated[command]
end

-- The texts that stand for a flag.
local function forms(flag)
    local texts = {}
    for _, key in ipairs({ "short", "old", "long" }) do
        if flag[key] then
            texts[#texts + 1] = (key == "long" and "--" or "-") .. flag[key]
        end
    end
    return texts
end

-- The flag of `word` that takes an argument, and where the argument starts in `word`: nil when it is
-- the next word.
local function taker(flags, word)
    local name, start = word:match("^(%-[^=]+)=()")
    for _, flag in ipairs(flags) do
        for _, form in ipairs(forms(flag)) do
            if form == word or form == name then
                return flag.arg and flag, form == name and start or nil
            end
        end
    end
    if not word:find("^%-[^-]") then
        return nil
    end
    -- Short flags in one word, where an argument can be joined to the last one.
    for at = 2, #word do
        local hit
        for _, flag in ipairs(flags) do
            hit = hit or flag.short == word:sub(at, at) and flag
        end
        if not hit or hit.arg then
            return hit, hit and at < #word and at + 1 or nil
        end
    end
end

-- `words` are the words of the command before `current`, the word to complete. Gives the matches as
-- `{ word, description }`, and the number of bytes before the name of a file in `current`: nil when
-- no file can come. Then whether a spec was found; with `bash`, `*` is not asked.
return function(words, current, bash)
    local function holds(part)
        return not part.condition or part.condition(words)
    end

    -- `spec` and the ones that it wraps.
    local function chain(spec)
        local parts, seen = {}, {}
        while spec and not seen[spec] and holds(spec) do
            seen[spec] = true
            parts[#parts + 1] = spec
            spec = spec.wraps and lookup(spec.wraps)
        end
        return parts
    end

    local function flags_of(parts)
        local flags = {}
        for _, part in ipairs(parts) do
            for _, flag in ipairs(part.flags or {}) do
                if holds(flag) then
                    flags[#flags + 1] = flag
                end
            end
        end
        return flags
    end

    local function subcommand(parts, word)
        for _, part in ipairs(parts) do
            local sub = (part.subcommands or {})[word]
            if sub and holds(sub) then
                return sub
            end
        end
    end

    local spec = lookup(words[1])
    if not spec and not bash and host.specs["*"] then
        spec = host.specs["*"](words, current)
    end
    -- The last source: a flags-only spec never hides a dynamic one.
    if not spec and not bash then
        spec = generated_spec(words[1])
    end
    local parts = chain(spec)
    local flags = flags_of(parts)
    -- The flag whose argument comes next, whether `--` came, and whether a subcommand can come.
    local waiting, plain, first = nil, false, true
    for at = 2, #words do
        local word = words[at]
        if waiting then
            waiting = nil
        elseif plain or not word:find("^%-.") then
            local sub = first and not plain and subcommand(parts, word)
            if sub then
                parts = chain(sub)
                flags = flags_of(parts)
            else
                first = false
            end
        elseif word == "--" then
            plain = true
        else
            local flag, start = taker(flags, word)
            waiting = flag and not start and flag or nil
        end
    end

    local found = {}
    -- `shown` is the text for the menu, when it is not the word.
    local function add(word, desc, shown)
        desc = tostring(desc or "")
        if word:sub(1, #current) == current and utf8.len(word) then
            found[#found + 1] = { word, utf8.len(desc) and desc or "", shown or "" }
        end
    end

    -- `skip` is the number of bytes of `current` before the argument. Gives false when the function
    -- gives false as its second value: a tool that says no file names come here.
    local function add_args(args, skip)
        local files = true
        if type(args) == "function" then
            args, files = args(words, current:sub(skip + 1))
        end
        for _, item in ipairs(args or {}) do
            local word, desc = item, nil
            if type(item) == "table" then
                word, desc = item[1], item[2]
            end
            add(current:sub(1, skip) .. word, desc)
        end
        return files ~= false
    end

    local skip = 0
    if not waiting and not plain then
        local flag, start = taker(flags, current)
        if flag and start then
            waiting, skip = flag, start - 1
        end
    end
    if waiting then
        local files = add_args(waiting.arg, skip)
        return found, waiting.files ~= false and files and skip or nil, true
    end

    local files = true
    for _, part in ipairs(parts) do
        for name, sub in pairs(first and not plain and part.subcommands or {}) do
            if holds(sub) then
                add(name, sub.desc)
            end
        end
        files = add_args(part.args, 0) and files and part.files ~= false
    end
    if not plain and current:find("^%-") then
        for _, flag in ipairs(flags) do
            -- One entry for the flag, with the forms that match; it inserts the first.
            local matching = {}
            for _, form in ipairs(forms(flag)) do
                if form:sub(1, #current) == current then
                    matching[#matching + 1] = form
                end
            end
            add(matching[1] or "", flag.desc, table.concat(matching, "  "))
        end
    end
    return found, files and 0 or nil, spec and true or false
end
