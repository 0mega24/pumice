# Records docs/demo/features/vi-mode.gif: vi keys: Escape, motions, cw, x, u and history with k.
# Run from the repo root: make demos TAPES=docs/demo/features/vi-mode.tape

Output docs/demo/features/vi-mode.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "set -o vi" Enter Sleep 800ms
Type "echo hello wrold" Sleep 600ms Escape Sleep 400ms
Type "b" Sleep 500ms Type "cw" Sleep 500ms Type "world" Sleep 500ms Escape Sleep 500ms
Type "0" Sleep 300ms Type "w" Sleep 300ms Type "~" Sleep 800ms Enter Sleep 1200ms
Escape Type "k" Sleep 1000ms Type "x" Sleep 500ms Type "u" Sleep 1000ms Enter Sleep 1500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
