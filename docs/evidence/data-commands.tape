# The data commands of the |> pipeline, in a psh built with data. Record, from the repo root:
# nix develop -c cargo build -p psh --features data && docs/evidence/record.sh data-commands

Output target/evidence/data-commands.gif
Output target/evidence/data-commands.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1200
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && cd "$(mktemp -d)" && export HOME=$PWD && unset PS1 XDG_DATA_HOME XDG_CONFIG_HOME` Enter
Type `printf 'USER  PID %%CPU %%MEM COMMAND\nroot    1  0.0  0.1 /sbin/init\nann    42 12.5  3.0 cc -O2 main.c\nbob    77 48.0  9.5 firefox\nann    90 22.1  1.2 rg -n todo\n' >ps.txt` Enter
Type `printf 'region,total,note\nnorth,120,first\nsouth,7.5,small\neast,300,best\n' >x.csv && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "# where reads > as a comparison, with no quotes" Enter Sleep 600ms
Type "cat ps.txt |> from ssv -m 1 |> where %CPU > 10 |> sort-by %MEM -r |> first 5" Sleep 300ms Enter Sleep 3s
Type "# open reads a file by its extension" Enter Sleep 600ms
Type "open x.csv |> select region total |> where total >= 100" Sleep 300ms Enter Sleep 2500ms
Type "open x.csv |> length" Sleep 300ms Enter Sleep 1500ms
Type "clear" Enter Sleep 500ms
Type "# another redirection after where is a syntax error, and writes no file" Enter Sleep 600ms
Type "open x.csv |> where total >> out" Sleep 300ms Enter Sleep 1500ms
Type "ls" Sleep 300ms Enter Sleep 2000ms
Type "# an unknown extension names the ones that open reads" Enter Sleep 600ms
Type "open x.yaml |> length" Sleep 300ms Enter Sleep 3s
Type "exit" Sleep 300ms Enter Sleep 1500ms

Hide
Type `d=$PWD && cd / && rm -rf "${d:?}"` Enter Sleep 1s
