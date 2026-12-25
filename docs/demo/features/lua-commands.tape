# Records docs/demo/features/lua-commands.gif: psh.command, psh.alias, psh.abbr and psh.var: commands and words of your own.
# Run from the repo root: make demos TAPES=docs/demo/features/lua-commands.tape

Output docs/demo/features/lua-commands.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' 'psh.command("greet", function(args)' '  print("hello, " .. (args[1] or "world")) end, { desc = "say hello" })' 'psh.alias("la", "ls -A")' 'psh.abbr("gco", "git checkout")' 'psh.var.GREETING = "hi from Lua"' > .config/pumice/config.lua` Enter
Type `mkdir w && cd w && touch a.txt` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat ~/.config/pumice/config.lua` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type "psh" Enter Sleep 1500ms
Type "greet pumice" Enter Sleep 1200ms
Type "greet | tr a-z A-Z" Enter Sleep 1200ms
Type "la" Enter Sleep 1200ms
Type "gco " Sleep 1200ms Ctrl+U Sleep 300ms
Type "echo $GREETING" Enter Sleep 1000ms
Type "doc greet" Enter Sleep 1500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
