# Records docs/demo/features/highlight.gif: syntax highlighting as you type: an unknown command is marked until it is fixed.
# Run from the repo root: make demos TAPES=docs/demo/features/highlight.tape

Output docs/demo/features/highlight.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "ehco hello" Sleep 1500ms
Ctrl+U Sleep 300ms Type "echo hello" Sleep 1500ms
Enter Sleep 1200ms
Type `if [ -d "$HOME" ]; then echo 'home'; fi # a comment` Sleep 2500ms Enter Sleep 1500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
