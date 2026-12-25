# Records docs/demo/features/plugin-local.gif: a plugin of your own: a lazy `todo` command with its own completion.
# Run from the repo root: make demos TAPES=docs/demo/features/plugin-local.tape

Output docs/demo/features/plugin-local.gif
Source docs/demo/features/_setup.tape

Hide
Type `mkdir -p src/todo/lua/todo src/todo/completions` Enter
Type `printf '%s\n' 'return {' '    name = "todo",' '    lazy = { commands = { "todo" }, completions = { "todo" } },' '}' > src/todo/plugin.lua` Enter
Type `printf '%s\n' 'local file = (psh.env.XDG_DATA_HOME or psh.env.HOME .. "/.local/share") .. "/todo.txt"' 'psh.command("todo", function(args)' '    local verb = table.remove(args, 1)' '    if verb == "add" then' '        local f = assert(io.open(file, "a"))' '        f:write(table.concat(args, " "), "\n")' '        f:close()' '    elseif verb == "list" or verb == nil then' '        local n = 0' '        if io.open(file) then for line in io.lines(file) do n = n + 1; print(n .. ". " .. line) end end' '    else' '        io.stderr:write("todo: add TEXT... or list\n")' '        return 2' '    end' 'end, { desc = "a tiny to-do list" })' > src/todo/lua/todo/init.lua` Enter
Type `printf '%s\n' 'return {' '    files = false,' '    subcommands = {' '        add = { desc = "add an item", files = false },' '        list = { desc = "show the items" },' '    },' '}' > src/todo/completions/todo.lua` Enter
Type `printf '%s\n' 'psh.plugin("~/src/todo")' > .config/pumice/config.lua` Enter
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `find src/todo -type f` Sleep 400ms Enter Sleep 2500ms
Type `cat src/todo/plugin.lua .config/pumice/config.lua` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type "psh" Enter Sleep 1500ms
Type "todo add buy coffee" Enter Sleep 900ms
Type "todo add water the plants" Enter Sleep 900ms
Type "todo" Enter Sleep 1500ms
Type "todo " Sleep 400ms Tab Sleep 2000ms Ctrl+C Sleep 300ms Ctrl+U Sleep 300ms Ctrl+U Sleep 400ms
Type "plugin list" Enter Sleep 2000ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
