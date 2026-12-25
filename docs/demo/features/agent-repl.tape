# Records docs/demo/features/agent-repl.gif: psh --agent --repl: one line at a time, with the state kept and a status after each input.
# Run from the repo root: make demos TAPES=docs/demo/features/agent-repl.tape

Output docs/demo/features/agent-repl.gif
Source docs/demo/features/_setup.tape

Hide
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Ctrl+D Sleep 500ms
Type "psh --agent --repl" Enter Sleep 1200ms
Type "x=41; cd /usr" Enter Sleep 1000ms
Type "echo $((x + 1)) in $PWD" Enter Sleep 1200ms
Type "false" Enter Sleep 1200ms
Type "echo still here" Enter Sleep 1500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
