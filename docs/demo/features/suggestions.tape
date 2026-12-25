# Records docs/demo/features/suggestions.gif: autosuggestions from history: Right takes all of it, Alt-F one word.
# Run from the repo root: make demos TAPES=docs/demo/features/suggestions.tape

Output docs/demo/features/suggestions.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `printf '%s\n' 'git log --oneline -5' 'echo hello from pumice' 'make check full' > .bash_history && psh -c 'history import bash' >/dev/null` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "ech" Sleep 1500ms
Right Sleep 800ms Enter Sleep 1500ms
Type "make" Sleep 1500ms
Alt+F Sleep 1000ms Alt+F Sleep 1200ms Ctrl+U Sleep 500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
