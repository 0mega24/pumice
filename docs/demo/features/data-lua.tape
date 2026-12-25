# Records docs/demo/features/data-lua.gif: psh.data.command and psh.table.format: data commands and cell formats written in Lua.
# Run from the repo root: make demos TAPES=docs/demo/features/data-lua.tape

Output docs/demo/features/data-lua.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' 'psh.data.command("top", function(rows, args)' '  table.sort(rows, function(a, b) return a.total > b.total end)' '  return { table.unpack(rows, 1, tonumber(args[1]) or 3) }' 'end)' 'psh.table.format("total", function(v) return string.format("$%.2f", v) end)' > .config/pumice/config.lua` Enter
Type `mkdir w && cd w` Enter
Type `printf 'region,total,units\nnorth,120,4\nsouth,75,3\neast,310,9\nnorth,95,2\n' > sales.csv` Enter
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat ~/.config/pumice/config.lua` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type "psh" Enter Sleep 1500ms
Type "open sales.csv |> top 2" Enter Sleep 3000ms
Type "open sales.csv |> top 2 | cat" Enter Sleep 2500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
