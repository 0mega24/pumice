-- Ctrl-R (history), Ctrl-T (files) and Alt-C (folders) with fzf. It draws on the terminal itself,
-- and its choice is its output. No choice (Esc) changes nothing.
local function quote(text)
    return "'" .. text:gsub("'", "'\\''") .. "'"
end

-- The choice of `fzf` on the lines that `source` writes, or nil.
local function choose(source, options)
    local status, out = psh.run((source and source .. " | " or "") .. "command fzf " .. (options or ""))
    return status == 0 and out ~= "" and out:gsub("\n$", "") or nil
end

psh.bind("ctrl-r", function(line)
    local file = os.tmpname()
    local list = io.open(file, "w")
    -- shortcut: a command of many lines is many choices; use `--read0` when that matters.
    list:write(table.concat(psh.history.search(""), "\n"))
    list:close()
    local picked = choose(nil, "--scheme=history --query=" .. quote(line) .. " <" .. file)
    os.remove(file)
    return picked
end)

psh.bind("ctrl-t", function(line, cursor)
    local picked = choose(psh.env.FZF_CTRL_T_COMMAND)
    if picked then
        local text = quote(picked)
        return line:sub(1, cursor) .. text .. line:sub(cursor + 1), cursor + #text
    end
end)

psh.bind("alt-c", function()
    local picked = choose(psh.env.FZF_ALT_C_COMMAND, psh.env.FZF_ALT_C_COMMAND and "" or "--walker=dir,follow,hidden")
    if picked then
        io.stderr:write(select(3, psh.run("command cd -- " .. quote(picked))))
    end
end)
