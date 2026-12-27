# Evidence for psh-wtx.8 (decision 0064): a bomb of two functions and a loop under --agent, a file and an allocation at the limit of --limits, and one usage error. Record: docs/evidence/record.sh limits

Output target/evidence/limits.gif
Output target/evidence/limits.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1500
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 12ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && d=$(mktemp -d) && export HOME="$d" && unset XDG_CONFIG_HOME ENV && cd "$d" && ulimit -c 0 && clear` Enter
Show

# Two functions that start each other: the guard does not see it. A small limit, to spare the host.
Type `psh --agent --limits pids=200 -c 'a() { b | b; }; b() { a | a; }; a'; echo "status $?"` Sleep 300ms Enter Sleep 5s
Type `psh --agent --limits pids=200 -c 'while :; do sleep 5 & done'; echo "status $?"` Sleep 300ms Enter Sleep 3s
Type "clear" Enter Sleep 600ms
Type `psh --agent -c 'ulimit -S -f; ulimit -H -f'` Sleep 300ms Enter Sleep 1500ms
Type `psh --limits file_size=1M -c 'head -c 2M /dev/zero >big; echo "status $?"'` Sleep 300ms Enter Sleep 1500ms
Type `psh --limits memory=100M -c 'x=a; while :; do x=$x$x; done'; echo "status $?"` Sleep 300ms Enter Sleep 1500ms
Type `psh --limits swap=1G -c :; echo "status $?"` Sleep 300ms Enter Sleep 1500ms

Hide
Type `cd / && rm -rf "${d:?}"` Enter Sleep 500ms
