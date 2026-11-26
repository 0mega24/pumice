# Evidence for psh-0tq.2: the command trace of `--trace-fd` under `--agent`, with a failing command, and one usage error. Record: docs/evidence/record.sh agent-trace

Output target/evidence/agent-trace.gif
Output target/evidence/agent-trace.txt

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
Type `psh --agent --trace-fd 3 -c 'echo hi; env true; env echo a | env cat; false; echo no' 3>&1` Sleep 300ms Enter Sleep 3s
Type `echo "status $?"` Sleep 300ms Enter Sleep 1s
# A trace file that can not be opened: this is the error case.
Type `psh --trace /no/file -c :` Sleep 300ms Enter Sleep 1500ms
Ctrl+D Sleep 1s

Hide
Type `cd / && rm -rf "${d:?}"` Enter Sleep 500ms
