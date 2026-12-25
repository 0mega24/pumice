# Records docs/demo/features/async-prompt.gif: a prompt part that takes 1.5 s, first run before each prompt, then async: the prompt and your typing never wait.
# Run from the repo root: make demos TAPES=docs/demo/features/async-prompt.tape

Output docs/demo/features/async-prompt.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' 'psh.prompt { left = {' '  function() return "\27[1;94m" .. psh.var.PWD:match("[^/]*$") .. "\27[0m" end,' '  function() local _, out = psh.run("sleep 1.5; echo 3 changed")' '    return " \27[33m" .. out:gsub("\n", "") .. "\27[0m" end,' '  " \27[1;97m$\27[0m " } }' > ~/sync.lua` Enter
Type `printf '%s\n' 'psh.prompt { left = {' '  function() return "\27[1;94m" .. psh.var.PWD:match("[^/]*$") .. "\27[0m" end,' '  { async = { "sh", "-c", "sleep 1.5; echo 3 changed" }, placeholder = " \27[2m...\27[0m",' '    render = function(out) return " \27[33m" .. out:gsub("\n", "") .. "\27[0m" end },' '  " \27[1;97m$\27[0m " } }' > ~/async.lua` Enter
Type `rm ~/.pshrc` Enter
Type `mkdir app && cd app` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat ~/sync.lua` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type "cp ~/sync.lua ~/.config/pumice/config.lua; psh" Enter Sleep 2500ms
Type "echo one" Enter Sleep 2300ms
Type "echo two" Enter Sleep 2300ms
Type "exit" Enter Sleep 800ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type `diff ~/sync.lua ~/async.lua` Sleep 400ms Enter Sleep 4000ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type "cp ~/async.lua ~/.config/pumice/config.lua; psh" Enter Sleep 300ms
Type "echo typed at once" Sleep 1800ms Enter Sleep 300ms
Type "echo and again" Sleep 1800ms Enter Sleep 2000ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
