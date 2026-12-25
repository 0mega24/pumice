# Records docs/demo/features/did-you-mean.gif: a mistyped command: psh names the command you meant.
# Run from the repo root: make demos TAPES=docs/demo/features/did-you-mean.tape

Output docs/demo/features/did-you-mean.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "gti status" Sleep 600ms Enter Sleep 1500ms
Type "ecoh hi" Sleep 600ms Enter Sleep 1500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
