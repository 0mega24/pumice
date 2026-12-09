-- The recipes of the justfile, with the doc comment of each. `just --dump` reads the file and runs no recipe.

-- One word as shell text; a word of the line is quoted, never run.
local function quote(text)
    return "'" .. (text:gsub("'", "'\\''")) .. "'"
end

-- The recipes of the justfile that the flags of `words` name; `-f` and `-d` pass on to `just`.
local function recipes(words)
    local code = "just --dump --dump-format json"
    local file = psh.args.flag(words, "f", "justfile")
    local dir = psh.args.flag(words, "d", "working-directory")
    if file then
        code = code .. " --justfile " .. quote(file)
    end
    if dir then
        code = code .. " --working-directory " .. quote(dir)
    end
    local _, out = psh.run(code)
    local ok, data = pcall(psh.json, out)
    local found = {}
    if ok and type(data.recipes) == "table" then
        for name, recipe in pairs(data.recipes) do
            found[#found + 1] = { name, recipe.doc }
        end
    end
    table.sort(found, function(a, b) return a[1] < b[1] end)
    return found, false
end

return {
    files = false,
    args = recipes,
    flags = {
        { short = "f", long = "justfile", desc = "Read this justfile", arg = {} },
        { short = "d", long = "working-directory", desc = "Run in this folder", arg = {} },
    },
}
