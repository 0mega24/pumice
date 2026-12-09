-- Ctrl-T picks with `tv` for the word before the cursor, and the choice replaces that word, quoted.
-- shortcut: only the word before the cursor is the query, and a word with quotes is not read as one.
local function quote(text)
    return "'" .. text:gsub("'", "'\\''") .. "'"
end

psh.bind("ctrl-t", function(line, cursor)
    local word = line:sub(1, cursor):match("%S*$")
    -- Its screen is on the terminal; the choice is its output.
    local status, out = psh.run("command tv --inline --input " .. quote(word) .. " 2>/dev/tty")
    if status ~= 0 or out == "" then
        return
    end
    local text = quote((out:gsub("\n$", "")))
    local start = cursor - #word
    return line:sub(1, start) .. text .. line:sub(cursor + 1), start + #text
end)
