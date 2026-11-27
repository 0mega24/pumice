# Evidence for psh-0tq.2: `--timeout` on a sleep, `--cmd-timeout` with the next command running, `--rlimit nofile`, and one usage error. Record: docs/evidence/record.sh agent-timeouts

Output target/evidence/agent-timeouts.gif
Output target/evidence/agent-timeouts.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 12ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && d=$(mktemp -d) && cd "$d" && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
Type `psh --timeout 1 -c 'echo start; sleep 9; echo no'; echo "status $?"` Sleep 300ms Enter Sleep 2500ms
Type `psh --cmd-timeout 1 -c 'sleep 9; echo "next command, status $?"'` Sleep 300ms Enter Sleep 2500ms
Type `psh --rlimit nofile=16 -c 'ulimit -n; exec 19<&0; echo no'; echo "status $?"` Sleep 300ms Enter Sleep 1500ms
# A bad value: this is the error case.
Type `psh --timeout 0 -c :` Sleep 300ms Enter Sleep 1500ms
Ctrl+D Sleep 1s

Hide
Type `cd / && rm -rf "${d:?}"` Enter Sleep 500ms
