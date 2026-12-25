# Records docs/demo/features/sql-commands.gif: SQL on the output of any command: df, ls and the processes of this shell.
# Run from the repo root: make demos TAPES=docs/demo/features/sql-commands.tape

Output docs/demo/features/sql-commands.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "df -h / /tmp |> from ssv -a |> select Filesystem Size Avail" Enter Sleep 3000ms
Ctrl+L
Type `ls /run/current-system/sw/bin |> sql "select substr(name, 1, 1) letter, count(*) n from it group by 1 order by 2 desc limit 5"` Enter Sleep 3500ms
Ctrl+L
Type "sleep 300 & sleep 301 & sleep 302 &" Enter Sleep 1000ms
Type `ps |> where ppid == $$ |> sql "select name, count(*) n, sum(rss) / 1024 kib from it group by name"` Enter Sleep 3500ms
Type "kill %1 %2 %3" Enter Sleep 800ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
