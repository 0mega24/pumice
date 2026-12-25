# Records docs/demo/features/sql-xml.gif: XML through SQL: yq turns a feed into JSON, and |> takes it from there.
# Run from the repo root: make demos TAPES=docs/demo/features/sql-xml.tape

Output docs/demo/features/sql-xml.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `mkdir w && cd w` Enter
Type `printf '%s\n' '<feed>' '  <item><title>pumice 0.1.0</title><downloads>420</downloads></item>' '  <item><title>pumice 0.0.9</title><downloads>97</downloads></item>' '  <item><title>quarry 0.2.0</title><downloads>133</downloads></item>' '</feed>' > feed.xml` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "cat feed.xml" Enter Sleep 2500ms
Type `yq -p xml -o json .feed.item feed.xml |> from json |> sql "select title, cast(downloads as int) n from it where n > 100 order by n desc"` Enter Sleep 4000ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
