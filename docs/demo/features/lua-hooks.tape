# Records docs/demo/features/lua-hooks.gif: psh.hook: run Lua on cd, after slow commands, on a missing command and before history.
# Run from the repo root: make demos TAPES=docs/demo/features/lua-hooks.tape

Output docs/demo/features/lua-hooks.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' 'psh.hook("cd", function(old, new) io.stderr:write("now in ", new, "\n") end)' 'psh.hook("post_exec", function(cmd, status, secs)' '  if secs > 1 then io.stderr:write(cmd, " took ", secs, " s\n") end end)' 'psh.hook("not_found", function(name) io.stderr:write("try: nix shell nixpkgs#", name, "\n") end)' 'psh.hook("history_add", function(line) return not line:find("secret") end)' > .config/pumice/config.lua` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat ~/.config/pumice/config.lua` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type "psh" Enter Sleep 1500ms
Type "cd /usr" Enter Sleep 1200ms
Type "sleep 2" Enter Sleep 3000ms
Type "cowsay hi" Enter Sleep 1500ms
Type "echo secret=hunter2" Enter Sleep 800ms
Type "fc -l -3" Enter Sleep 2000ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
