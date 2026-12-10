-- The flags of a man page (man or mdoc source, already decompressed) as a completion spec, and that
-- spec as Lua source. The page is only read as text.

local ESCAPES = { ["-"] = "-", e = "\\", ["&"] = "", [" "] = " ", ["(em"] = "-", ["(aq"] = "'" }

-- The text without font changes and with the escapes that stand for a character.
local function clean(text)
    text = text:gsub("\\f%b[]", ""):gsub("\\f%(..", ""):gsub("\\f.", "")
    text = text:gsub("\\(%(..)", function(name)
        return ESCAPES[name] or ""
    end)
    text = text:gsub("\\(.)", function(char)
        return ESCAPES[char] or char
    end)
    return text
end

-- The words of the arguments of a macro line; a quoted text is one word.
local function words(rest)
    local found, at = {}, 1
    while true do
        at = rest:find("%S", at)
        if not at then
            return found
        end
        local from, to = at, nil
        local _
        if rest:sub(at, at) == '"' then
            to = (rest:find('"', at + 1, true) or #rest + 1) - 1
            from = at + 1
            at = to + 2
        else
            _, to = rest:find("%S+", at)
            at = to + 1
        end
        found[#found + 1] = rest:sub(from, to)
    end
end

-- Macros of the man format that set the font of their arguments; the ones with one letter put a
-- space between the arguments, the others none.
local FONT = { B = 1, I = 1, BR = 1, BI = 1, IB = 1, IR = 1, RB = 1, RI = 1 }

-- The text of a line of a man page, or nil when the line is a macro that has no text.
local function text_of(line)
    local macro, rest = line:match("^[.']%s*(%a+)%s*(.*)$")
    if not macro then
        return line:sub(1, 1) ~= "." and line or nil
    end
    if FONT[macro] then
        return table.concat(words(rest), #macro == 1 and " " or "")
    end
end

-- The flag that a list of forms (`-v, --verbose`, `--width=N`) names, or nil when it is not one.
local function flag_of(tag)
    local flag
    for piece in clean(tag):gmatch("[^,]+") do
        local dashes, name, rest = piece:match("^%s*(%-%-?)(%w[%w_.+-]*)(.*)$")
        if name then
            flag = flag or {}
            flag[dashes == "--" and "long" or #name == 1 and "short" or "old"] = name
            flag.arg = rest:find("%S") and {} or flag.arg
        elseif not flag then
            return nil
        end
    end
    return flag
end

-- The first sentence of the lines, at most 80 characters.
local function sentence(lines)
    local text = clean(table.concat(lines, " ")):gsub("%s+", " "):gsub("^ ", ""):gsub(" $", "")
    local stop = text:find("%.%s") or text:sub(-1) == "." and #text
    text = stop and text:sub(1, stop - 1) or text
    local cut = utf8.len(text) and utf8.len(text) > 80 and utf8.offset(text, 81)
    text = cut and text:sub(1, cut - 1) or text
    return text ~= "" and text or nil
end

-- Words of a mdoc line that are macros, not text.
local function is_macro(word)
    return word:match("^%u%l$") ~= nil
end

-- The flag of the arguments of `.It` in mdoc, or nil.
local function mdoc_flag(tokens)
    local flag, at = nil, 1
    while tokens[at] do
        local token = tokens[at]
        if token == "Fl" and tokens[at + 1] == "Fl" and tokens[at + 2] then
            flag = flag or {}
            flag.long = tokens[at + 2]
            at = at + 3
        elseif token == "Fl" and tokens[at + 1] and not is_macro(tokens[at + 1]) then
            flag = flag or {}
            local name = tokens[at + 1]
            flag[#name == 1 and "short" or "old"] = name
            at = at + 2
        elseif token == "Ar" and flag then
            flag.arg = {}
            at = at + 1
        elseif token == "Op" then
            break
        elseif flag or token ~= "Fl" then
            at = at + 1
        else
            return nil
        end
    end
    return flag
end

-- Adds the flag with the description to `flags`, unless a form of it came before.
local function add(flags, seen, flag, lines)
    if not flag then
        return
    end
    local keys = {}
    for _, key in ipairs({ "short", "old", "long" }) do
        if flag[key] then
            keys[#keys + 1] = key .. flag[key]
        end
    end
    for _, key in ipairs(keys) do
        if seen[key] then
            return
        end
    end
    for _, key in ipairs(keys) do
        seen[key] = true
    end
    flag.desc = sentence(lines)
    flags[#flags + 1] = flag
end

local function parse(page)
    local lines = {}
    for line in page:gmatch("[^\n]*") do
        if not line:find("^[.']\\\"") then
            lines[#lines + 1] = line
        end
    end
    local mdoc = false
    for _, line in ipairs(lines) do
        mdoc = mdoc or line:find("^%.D[dt]") ~= nil
    end
    local flags, seen = {}, {}
    for at, line in ipairs(lines) do
        local macro, rest = line:match("^%.(%a+)%s*(.*)$")
        local flag, first
        if mdoc and macro == "It" then
            flag, first = mdoc_flag(words(rest)), at + 1
        elseif not mdoc and macro == "TP" then
            flag, first = flag_of(text_of(lines[at + 1] or "") or ""), at + 2
        elseif not mdoc and macro == "IP" then
            flag, first = flag_of(words(rest)[1] or ""), at + 1
        end
        local desc = {}
        for n = first or 1, flag and #lines or 0 do
            local text = lines[n]
            text = mdoc and text:sub(1, 1) ~= "." and text or not mdoc and text_of(text)
            -- A macro or a blank line ends the text of the item.
            if not text or text == "" then
                break
            end
            desc[#desc + 1] = text
        end
        add(flags, seen, flag, desc)
    end
    return #flags > 0 and { flags = flags } or nil
end

-- The flags of the text of `CMD --help` in the GNU style, or nil when it has none. A flag line has
-- its forms, then two spaces or a tab, then the text; deeper lines after it go on with the text.
local function parse_help(text)
    local lines = {}
    for line in text:gmatch("[^\n]*") do
        lines[#lines + 1] = line
    end
    local flags, seen = {}, {}
    for at, line in ipairs(lines) do
        local body = line:match("^%s+(%-.*)$")
        local flag, desc = nil, {}
        if body then
            body = body:gsub("\t", "  ")
            local stop = body:find("%s%s")
            flag = flag_of(stop and body:sub(1, stop - 1) or body)
            desc[1] = stop and body:sub(stop) or ""
        end
        for n = at + 1, flag and #lines or 0 do
            local more = lines[n]
            if #more:match("^%s*") <= #line:match("^%s*") or more:find("^%s*%-") then
                break
            end
            desc[#desc + 1] = more
        end
        add(flags, seen, flag, desc)
    end
    return #flags > 0 and { flags = flags } or nil
end

-- A Lua string literal; control characters are escaped, so the text stays on one line.
local function quote(text)
    return '"' .. text:gsub('[\\"%c]', function(char)
        if char == "\\" or char == '"' then
            return "\\" .. char
        end
        return string.format("\\%03d", char:byte())
    end) .. '"'
end

local function write(spec)
    local out = { "-- generated by psh", "return {", "    flags = {" }
    for _, flag in ipairs(spec.flags) do
        local parts = {}
        for _, key in ipairs({ "short", "old", "long", "desc" }) do
            if flag[key] then
                parts[#parts + 1] = key .. " = " .. quote(flag[key])
            end
            if key == "long" and flag.arg then
                parts[#parts + 1] = "arg = {}"
            end
        end
        out[#out + 1] = "        { " .. table.concat(parts, ", ") .. " },"
    end
    out[#out + 1] = "    },"
    out[#out + 1] = "}"
    return table.concat(out, "\n") .. "\n"
end

return { parse = parse, parse_help = parse_help, write = write }
