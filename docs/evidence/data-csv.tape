# CSV, SSV and TSV in the |> pipeline, in a psh built with data. Record, from the repo root:
# nix develop -c cargo build -p psh --features data && docs/evidence/record.sh data-csv

Output target/evidence/data-csv.gif
Output target/evidence/data-csv.txt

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
Type `printf 'USER  PID %%CPU COMMAND\nroot    1  0.0 /sbin/init splash\nann    42 12.5 sh -c  "sleep 60"\n' >ps.txt` Enter
Type `printf 'region,total,note\nnorth,120,"first, best"\nsouth,7.5\n' >sales.csv && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "# text in columns, as ps aux writes: COMMAND keeps its spaces" Enter Sleep 600ms
Type "cat ps.txt" Sleep 300ms Enter Sleep 1500ms
Type "cat ps.txt |> from ssv" Sleep 300ms Enter Sleep 2500ms
Type "# a CSV file into a table; a short record gives null" Enter Sleep 600ms
Type "cat sales.csv" Sleep 300ms Enter Sleep 1500ms
Type "cat sales.csv |> from csv" Sleep 300ms Enter Sleep 2500ms
Type "clear" Enter Sleep 500ms
Type "# CSV and TSV into a pipe" Enter Sleep 600ms
Type "cat ps.txt |> from ssv |> to csv | grep ann" Sleep 300ms Enter Sleep 2500ms
Type "cat sales.csv |> from csv |> to tsv | cat -A" Sleep 300ms Enter Sleep 2500ms
Type "# a record with too many fields is an error with status 1" Enter Sleep 600ms
Type `printf 'a,b\n1,2,3\n' |> from csv; echo "status $?"` Sleep 300ms Enter Sleep 3s
Type "exit" Sleep 300ms Enter Sleep 1500ms

Hide
Type `d=$PWD && cd / && rm -rf "${d:?}"` Enter Sleep 1s
