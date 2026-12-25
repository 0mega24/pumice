# Records docs/demo/features/data-output.gif: the same pipeline gives a table on a terminal and JSON lines into a pipe or a file.
# Run from the repo root: make demos TAPES=docs/demo/features/data-output.tape

Output docs/demo/features/data-output.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `mkdir w && cd w` Enter
Type `printf '%s\n' '[{"name":"ann","city":"Oslo","age":31,"langs":["rust","lua"]},' ' {"name":"bob","city":"Lima","age":27,"langs":["go"]},' ' {"name":"cy","city":"Oslo","age":45,"langs":["c","sh"]},' ' {"name":"dee","city":"Pune","age":38,"langs":["python"]}]' > users.json` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "open users.json |> select name age" Enter Sleep 2500ms
Type "open users.json |> select name age | cat" Enter Sleep 2500ms
Type "open users.json |> select name age > people.jsonl; wc -l people.jsonl" Enter Sleep 2000ms
Type "open users.json |> select name age |> to tsv" Enter Sleep 2500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
