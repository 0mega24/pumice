# The |> pipeline with JSON, in a psh built with data. Record, from the repo root:
# nix develop -c cargo build -p psh --features data && docs/evidence/record.sh data-core

Output target/evidence/data-core.gif
Output target/evidence/data-core.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && cd "$(mktemp -d)" && export HOME=$PWD && unset PS1 XDG_DATA_HOME XDG_CONFIG_HOME` Enter
Type `printf '{"ts":1,"level":"info","msg":"start"}\n{"ts":2,"level":"error","msg":"disk full","code":28}\n' >log.json && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "cat log.json" Sleep 300ms Enter Sleep 1500ms
Type "# a table on a terminal" Enter Sleep 600ms
Type "cat log.json |> from jsonl" Sleep 300ms Enter Sleep 2500ms
Type "# JSON lines into a pipe, one document into a file" Enter Sleep 600ms
Type "cat log.json |> from jsonl | grep error" Sleep 300ms Enter Sleep 2s
Type "cat log.json |> from jsonl |> to json >all.json; cat all.json" Sleep 300ms Enter Sleep 2500ms
Type "clear" Enter Sleep 500ms
Type "# bad JSON is an error with status 1" Enter Sleep 600ms
Type `echo '{oops' |> from json; echo "status $?"` Sleep 300ms Enter Sleep 2500ms
Type "# --posix keeps the POSIX meaning: pipe, then write the file b" Enter Sleep 600ms
Type `psh --posix -c 'echo hi |> b; ls b; wc -c <b'` Sleep 300ms Enter Sleep 3s
Type "exit" Sleep 300ms Enter Sleep 1500ms

Hide
Type `d=$PWD && cd / && rm -rf "${d:?}"` Enter Sleep 1s
