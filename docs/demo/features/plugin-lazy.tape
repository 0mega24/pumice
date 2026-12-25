# Records docs/demo/features/plugin-lazy.gif: 25 lazy plugins: nothing loads at start; a plugin loads when you first run its command, in well under a millisecond.
# Run from the repo root: make demos TAPES=docs/demo/features/plugin-lazy.tape

Output docs/demo/features/plugin-lazy.gif
Source docs/demo/features/_setup.tape

Hide
Type `for i in $(seq 25); do mkdir -p plugins/p$i/lua/p$i && printf 'return { name = "p%s", lazy = { commands = { "p%s" } } }\n' $i $i > plugins/p$i/plugin.lua && printf 'psh.command("p%s", function() print("p%s: loaded on first use") end)\n' $i $i > plugins/p$i/lua/p$i/init.lua; done` Enter
Type `printf '%s\n' 'for i = 1, 25 do psh.plugin("~/plugins/p" .. i) end' > .config/pumice/config.lua` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `ls plugins | wc -l` Sleep 400ms Enter Sleep 1500ms
Type `cat plugins/p7/plugin.lua .config/pumice/config.lua` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type "psh" Enter Sleep 1200ms
Type "timings" Enter Sleep 3500ms
Hide
Type "clear" Enter Sleep 300ms
Show
Type "p7" Enter Sleep 1200ms
Type "timings" Enter Sleep 3500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
