# Records docs/demo/features/job-control.gif: job control: background jobs, Ctrl-Z, bg, fg and Ctrl-C.
# Run from the repo root: make demos TAPES=docs/demo/features/job-control.tape

Output docs/demo/features/job-control.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "sleep 300 &" Enter Sleep 800ms
Type "sleep 200" Enter Sleep 1000ms Ctrl+Z Sleep 1000ms
Type "jobs" Enter Sleep 1200ms
Type "bg %2" Enter Sleep 1000ms
Type "fg %1" Enter Sleep 1200ms Ctrl+C Sleep 1000ms
Type "jobs" Enter Sleep 1000ms
Type "kill %2; wait" Enter Sleep 1500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
