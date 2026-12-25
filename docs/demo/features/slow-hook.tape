# Records docs/demo/features/slow-hook.gif: a hook that hangs: stopped after one second, turned off after three times, and the shell is fast again.
# Run from the repo root: make demos TAPES=docs/demo/features/slow-hook.tape

Output docs/demo/features/slow-hook.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' 'psh.hook("prompt", function()' '  local t = os.clock()' '  while os.clock() - t < 5 do end  -- five seconds of work' 'end)' > .config/pumice/config.lua` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat ~/.config/pumice/config.lua` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type "psh" Enter Sleep 1500ms
Sleep 800ms
Enter Sleep 1800ms
Enter Sleep 1800ms
Type "echo fast again" Enter Sleep 1500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
