# Records docs/demo/features/zle-u.gif: zle -U types text at the next prompt, so a function can hand you a command to edit.
# Run from the repo root: make demos TAPES=docs/demo/features/zle-u.tape

Output docs/demo/features/zle-u.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `amend() { zle -U 'git commit --amend --no-edit'; }` Enter Sleep 1000ms

Type "amend" Enter Sleep 2500ms Ctrl+U Sleep 500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
