# Records docs/demo/features/multiline.gif: a command over several lines, recalled whole with Up.
# Run from the repo root: make demos TAPES=docs/demo/features/multiline.tape

Output docs/demo/features/multiline.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "for i in 1 2 3" Enter Sleep 500ms
Type "do echo item $i" Enter Sleep 500ms
Type "done" Enter Sleep 1500ms
Up Sleep 1500ms Enter Sleep 1500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
