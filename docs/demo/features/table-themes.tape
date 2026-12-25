# Records docs/demo/features/table-themes.gif: table looks: border styles, the themes by name and a theme of your own.
# Run from the repo root: make demos TAPES=docs/demo/features/table-themes.tape

Output docs/demo/features/table-themes.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' 'psh.table.theme("dusk", { border = "heavy",' '  styles = { table_border = "\27[35m", table_header = "\27[1;36m" } })' > .config/pumice/config.lua` Enter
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
Type "ls |> table --themes" Enter Sleep 2500ms
Ctrl+L
Type "open sales.csv |> table -b ascii" Enter Sleep 2000ms
Type "open sales.csv |> table -b markdown -I" Enter Sleep 2000ms
Ctrl+L
Type `lua 'psh.table { theme = "dusk" }'` Enter Sleep 800ms
Type "open sales.csv |> table" Enter Sleep 2500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
