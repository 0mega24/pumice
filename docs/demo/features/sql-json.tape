# Records docs/demo/features/sql-json.gif: JSON files as tables: filter, pick columns, sort, then SQL with GROUP BY.
# Run from the repo root: make demos TAPES=docs/demo/features/sql-json.tape

Output docs/demo/features/sql-json.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `mkdir w && cd w` Enter
Type `printf '%s\n' '[{"name":"ann","city":"Oslo","age":31,"langs":["rust","lua"]},' ' {"name":"bob","city":"Lima","age":27,"langs":["go"]},' ' {"name":"cy","city":"Oslo","age":45,"langs":["c","sh"]},' ' {"name":"dee","city":"Pune","age":38,"langs":["python"]}]' > users.json` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "open users.json |> table" Enter Sleep 2500ms
Type "open users.json |> where age > 30 |> select name city age |> sort-by age -r" Enter Sleep 3000ms
Ctrl+L
Type `open users.json |> sql "select city, count(*) people, avg(age) avg_age from it group by city order by people desc"` Enter Sleep 3500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
