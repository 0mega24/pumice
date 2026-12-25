# Records docs/demo/features/control.gif: psh --ctl: change a running shell from outside, and read its state as data.
# Run from the repo root: make demos TAPES=docs/demo/features/control.tape

Output docs/demo/features/control.gif
Source docs/demo/features/_setup.tape

Hide
Type `rm ~/.pshrc` Enter
Type `printf '%s\n' 'psh.prompt { left = "old> " }' > .config/pumice/config.lua` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "# psh --ctl talks to a shell at its prompt, so these run in the background, as from another terminal" Enter Sleep 1500ms
Type "(psh --ctl query > state.json &)" Enter Sleep 1000ms Enter Sleep 800ms
Type "open state.json |> get ok |> select pid status tty" Enter Sleep 2500ms
Type `printf '%s\n' 'psh.prompt { left = "new> " }' > ~/.config/pumice/config.lua` Enter Sleep 800ms
Type "(psh --ctl reload lua >/dev/null &)" Enter Sleep 2000ms
Type "(psh --ctl set var GREETING hello >/dev/null &)" Enter Sleep 1500ms
Type "echo $GREETING" Enter Sleep 2000ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
