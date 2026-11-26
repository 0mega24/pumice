# Evidence for psh-0tq.2: `--agent` with a JSON error line, `--clean-env` and `--env`, and one usage error. Record: docs/evidence/record.sh agent-core

Output target/evidence/agent-core.gif
Output target/evidence/agent-core.txt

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
Type `psh --agent -c 'echo start; nosuch; echo not-reached'` Sleep 300ms Enter Sleep 1500ms
Type `echo "status $?"` Sleep 300ms Enter Sleep 1s
Type `env -i A=1 B=2 PATH="$PATH" psh --clean-env --env A -c 'echo "$A ${B-unset}"'` Sleep 300ms Enter Sleep 1500ms
# `--env` is only valid with `--clean-env`: this is the error case.
Type `psh --env A -c :` Sleep 300ms Enter Sleep 1500ms
Ctrl+D Sleep 1s

Hide
Type `cd / && rm -rf "${d:?}"` Enter Sleep 500ms
