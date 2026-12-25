# Records docs/demo/features/wf-files.gif: a workflow: the biggest files of a folder, and the old ones, as rows.
# Run from the repo root: make demos TAPES=docs/demo/features/wf-files.tape

Output docs/demo/features/wf-files.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `mkdir w && cd w` Enter
Type `head -c 2000000 /dev/zero > disk.img && head -c 700000 /dev/zero > movie.mkv && echo hi > notes.txt && touch -d "60 days ago" disk.img notes.txt` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "ls |> where size > 100000 |> sort-by size -r |> select name size" Enter Sleep 3000ms
Type `ls |> where modified < $(date -d "30 days ago" +%s) |> select name modified` Enter Sleep 3000ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
