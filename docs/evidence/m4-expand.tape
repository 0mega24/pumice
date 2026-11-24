# Evidence for the PR of m4-expand (M4 B3 expansions): an interactive psh session.
# Record: docs/evidence/record.sh m4-expand

Output target/evidence/m4-expand.gif
Output target/evidence/m4-expand.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && cd "$(mktemp -d)" && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 500ms
Type "echo {a,b}{1..3} {01..10..3}" Sleep 300ms Enter Sleep 1300ms
Type "v=banana; echo ${v//a/b} ${v/%a/!} ${v:1:2} ${v^^}" Sleep 300ms Enter Sleep 1300ms
Type "name=v; echo ${!name}" Sleep 300ms Enter Sleep 1300ms
Type "cat <<<$v" Sleep 300ms Enter Sleep 1300ms
Type "diff <(echo one; echo two) <(echo one; echo 2)" Sleep 300ms Enter Sleep 1300ms
Type "function greet-me { echo hi $1; }" Sleep 300ms Enter Sleep 1300ms
Type "greet-me you" Sleep 300ms Enter Sleep 1300ms
Type "clear" Sleep 300ms Enter Sleep 600ms
Type "echo ${v:0:-9}" Sleep 300ms Enter Sleep 1300ms
Type "bad='a b'; echo ${!bad}" Sleep 300ms Enter Sleep 1300ms
Type "psh --posix -c 'echo {a,b}; echo ${0:1:2}'" Sleep 300ms Enter Sleep 4s

Hide
Ctrl+D
Type `cd /` Enter
