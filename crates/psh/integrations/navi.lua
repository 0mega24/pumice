-- Ctrl-G asks navi for a snippet with the line as the query; the snippet replaces the line.
local function quote(text)
    return "'" .. text:gsub("'", "'\\''") .. "'"
end

psh.bind("ctrl-g", function(line)
    -- Its screen is on the terminal; the snippet is its output. No choice (Esc) keeps the line.
    local status, out = psh.run("command navi --print --query " .. quote(line) .. " 2>/dev/tty")
    if status ~= 0 or out == "" then
        return
    end
    local text = out:gsub("\n$", "")
    return text, #text
end)
