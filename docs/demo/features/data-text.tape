# Records docs/demo/features/data-text.gif: text from any program becomes rows: from ssv, from csv and from json from a pipe.
# Run from the repo root: make demos TAPES=docs/demo/features/data-text.tape

Output docs/demo/features/data-text.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "printf 'name size\nalpha 10\nbeta 300\n' |> from ssv |> where size > 50" Enter Sleep 2500ms
Type "printf 'a,b\n1,2\n' |> from csv" Enter Sleep 2000ms
Ctrl+L
Type `echo '{"user":{"name":"ann","langs":["rust","lua"]}}' |> from json |> get user` Enter Sleep 2500ms
Type `echo '[1,2,3,4]' |> from json |> length` Enter Sleep 2000ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
