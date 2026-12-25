# Records docs/demo/features/data-find.gif: find marks a word in any cell, and get and length answer quick questions.
# Run from the repo root: make demos TAPES=docs/demo/features/data-find.tape

Output docs/demo/features/data-find.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `mkdir w && cd w` Enter
Type `printf '%s\n' '[{"name":"ann","city":"Oslo","age":31,"langs":["rust","lua"]},' ' {"name":"bob","city":"Lima","age":27,"langs":["go"]},' ' {"name":"cy","city":"Oslo","age":45,"langs":["c","sh"]},' ' {"name":"dee","city":"Pune","age":38,"langs":["python"]}]' > users.json` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "open users.json |> find Oslo" Enter Sleep 2500ms
Type "open users.json |> find Oslo |> length" Enter Sleep 1500ms
Type "open users.json |> first |> get langs" Enter Sleep 2500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
