# Records docs/demo/features/sql-logs.gif: JSON-lines logs: count the errors, find the slow requests.
# Run from the repo root: make demos TAPES=docs/demo/features/sql-logs.tape

Output docs/demo/features/sql-logs.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `mkdir w && cd w` Enter
Type `printf '%s\n' '{"t":"09:00","level":"info","msg":"start","ms":12}' '{"t":"09:01","level":"warn","msg":"slow query","ms":950}' '{"t":"09:02","level":"error","msg":"db timeout","ms":3000}' '{"t":"09:03","level":"info","msg":"request","ms":40}' '{"t":"09:04","level":"error","msg":"db timeout","ms":3000}' '{"t":"09:05","level":"info","msg":"request","ms":35}' > app.jsonl` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "open app.jsonl |> where level == error" Enter Sleep 2500ms
Type `open app.jsonl |> sql "select level, count(*) n, max(ms) worst_ms from it group by level order by n desc"` Enter Sleep 3500ms
Ctrl+L
Type "open app.jsonl |> where ms > 500 |> select t msg ms |> sort-by ms -r" Enter Sleep 3000ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
