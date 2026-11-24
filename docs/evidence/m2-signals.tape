# Evidence for 0029 (signal matrix): an interactive psh traps a signal its parent ignored, a failed exec keeps the shell, bg sets $!, kill takes -- -pgid. Record: docs/evidence/record.sh m2-signals

Output target/evidence/m2-signals.gif
Output target/evidence/m2-signals.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" HOME="$(mktemp -d)" && export XDG_DATA_HOME="$HOME/data" && cd "$HOME"` Enter
# The parent ignores USR1, so psh starts with it ignored.
Type `trap '' USR1 && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms

# An interactive shell can still trap a signal that was ignored at its start.
Type `trap 'echo caught USR1' USR1; kill -s USR1 $$` Sleep 300ms Enter Sleep 1s

# A failed exec does not end an interactive shell.
Type "exec /no/such/cmd" Sleep 300ms Enter Sleep 800ms
Type `echo "still here, status $?"` Sleep 300ms Enter Sleep 1s

# bg sets $!, and kill takes a process group after --.
Type "sleep 60" Sleep 300ms Enter Sleep 800ms
Ctrl+Z Sleep 800ms
Type "bg" Sleep 300ms Enter Sleep 800ms
Type `echo "pid $!"; kill -s TERM -- -$!` Sleep 300ms Enter Sleep 1s
Type "jobs" Sleep 300ms Enter Sleep 1s
Ctrl+D Sleep 1500ms

Hide
Type `cd /` Enter
