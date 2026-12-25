# Records docs/demo/features/data-sources.gif: row sources after |>: ls, ps, env and history give rows, not text.
# Run from the repo root: make demos TAPES=docs/demo/features/data-sources.tape

Output docs/demo/features/data-sources.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `mkdir w && cd w` Enter
Type `head -c 3000 /dev/urandom > big.bin && echo hi > small.txt && mkdir docs` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "ls |> sort-by size -r" Enter Sleep 2500ms
Type "env |> where name == HOME" Enter Sleep 2000ms
Ctrl+L
Type "echo one; echo two" Enter Sleep 500ms
Type "history |> last 2 |> select cmd exit" Enter Sleep 2500ms
Type "ps |> where pid == $$ |> select pid name" Enter Sleep 2500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
