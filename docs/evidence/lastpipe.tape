# Evidence for psh-jtr: `shopt -s lastpipe` with `read` and `mapfile`, `shopt -po lastpipe`, and one error. Record: docs/evidence/record.sh lastpipe

Output target/evidence/lastpipe.gif
Output target/evidence/lastpipe.txt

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
# An interactive shell has job control on, which keeps the old behavior.
Type "set +m" Sleep 300ms Enter Sleep 600ms
Type `echo a b | read x y; echo "[$x $y]"` Sleep 300ms Enter Sleep 1s
Type "shopt -s lastpipe" Sleep 300ms Enter Sleep 600ms
Type `echo a b | read x y; echo "[$x $y]"` Sleep 300ms Enter Sleep 1s
Type `printf '1\n2\n' | mapfile -t n; echo "${#n[@]}: ${n[*]}"` Sleep 300ms Enter Sleep 1s
# `lastpipe` is no name of `set -o`, as in bash: this is the error case.
Type "shopt -po lastpipe" Sleep 300ms Enter Sleep 1500ms
Type "shopt -p lastpipe; shopt -po monitor" Sleep 300ms Enter Sleep 1500ms
Ctrl+D Sleep 1s

Hide
Type `cd / && rm -rf "${d:?}"` Enter Sleep 500ms
