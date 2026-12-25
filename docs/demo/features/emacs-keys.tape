# Records docs/demo/features/emacs-keys.gif: emacs keys: cut a word, jump by words, paste and swap characters.
# Run from the repo root: make demos TAPES=docs/demo/features/emacs-keys.tape

Output docs/demo/features/emacs-keys.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "echo one two three" Sleep 600ms
Ctrl+W Sleep 700ms Ctrl+A Sleep 500ms Alt+F Sleep 500ms Type " " Ctrl+Y Sleep 900ms
Ctrl+E Sleep 300ms Type " fuor" Sleep 400ms Left Left Sleep 300ms Ctrl+T Sleep 900ms Enter Sleep 1500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
