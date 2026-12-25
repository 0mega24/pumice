# Records docs/demo/features/history-import.gif: history import: your zsh history comes along.
# Run from the repo root: make demos TAPES=docs/demo/features/history-import.tape

Output docs/demo/features/history-import.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `printf '%s\n' ': 1767000000:0;git status' ': 1767000100:2;cargo build --release' ': 1767000200:0;ssh build-box' > .zsh_history` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "history import zsh" Enter Sleep 1500ms
Type "fc -l -3" Enter Sleep 1500ms
Type "carg" Sleep 1500ms Ctrl+U Sleep 500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
