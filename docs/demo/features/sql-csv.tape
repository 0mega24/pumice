# Records docs/demo/features/sql-csv.gif: CSV through SQL: totals by region, then the same report as Markdown and CSV.
# Run from the repo root: make demos TAPES=docs/demo/features/sql-csv.tape

Output docs/demo/features/sql-csv.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `mkdir w && cd w` Enter
Type `printf 'region,total,units\nnorth,120,4\nsouth,75,3\neast,310,9\nnorth,95,2\n' > sales.csv` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "open sales.csv |> table" Enter Sleep 2500ms
Type `open sales.csv |> sql "select region, sum(total) total, sum(units) units from it group by 1 order by 2 desc"` Enter Sleep 3500ms
Ctrl+L
Type `open sales.csv |> sql "select region, sum(total) total from it group by 1" |> to md` Enter Sleep 2500ms
Type `open sales.csv |> where region == north |> to csv` Enter Sleep 2500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
