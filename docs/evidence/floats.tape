# Evidence for psh-9bl: float arithmetic, `printf` floats, the `timer` function, and the error of posix mode. Record: docs/evidence/record.sh floats

Output target/evidence/floats.gif
Output target/evidence/floats.txt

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
Type `echo $((10/4)) $((10/4.)) $((1./3))` Sleep 300ms Enter Sleep 1s
Type `printf '%.3f %e %g\n' 2.5 2.5 2.5` Sleep 300ms Enter Sleep 1s
Type `timer() { local start=$EPOCHREALTIME; "$@"; printf "Runtime: %.6f seconds\n" $(( EPOCHREALTIME - start )); }` Sleep 300ms Enter Sleep 600ms
Type "timer sleep 0.2" Sleep 300ms Enter Sleep 1500ms
# Posix mode has integer arithmetic only: this is the error case.
Type `psh --posix -c 'echo $((1.5))'; echo "status $?"` Sleep 300ms Enter Sleep 2s
Ctrl+D Sleep 1s

Hide
Type `cd / && rm -rf "${d:?}"` Enter Sleep 500ms
