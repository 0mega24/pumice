# Records docs/demo/features/autocd.gif: setopt autocd: type a folder name to go there.
# Run from the repo root: make demos TAPES=docs/demo/features/autocd.tape

Output docs/demo/features/autocd.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `mkdir -p projects/pumice` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "setopt autocd" Enter Sleep 800ms
Type "projects/pumice" Enter Sleep 1000ms
Type "pwd" Enter Sleep 1000ms
Type ".." Enter Sleep 800ms Type "pwd" Enter Sleep 1500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
