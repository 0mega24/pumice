# Records docs/demo/features/self-documenting.gif: `## name: text` comments make functions list themselves with doc; help shows a built-in.
# Run from the repo root: make demos TAPES=docs/demo/features/self-documenting.tape

Output docs/demo/features/self-documenting.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" '## mkcd: make a folder and go in' 'mkcd() { mkdir -p -- "$1" && cd -- "$1"; }' '## serve: share this folder on port 8000' 'serve() { python3 -m http.server 8000; }' > .pshrc` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "doc" Enter Sleep 2000ms
Type "doc mkcd" Enter Sleep 1500ms
Type "help cd" Enter Sleep 3000ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
