# Evidence for PR 39 (M4 Z1 globs): `**/`, glob qualifiers and shopt in an interactive psh. Record: docs/evidence/record.sh m4-globs

Output target/evidence/m4-globs.gif
Output target/evidence/m4-globs.txt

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
Type `mkdir -p d/sub && printf 12345 >a.txt && printf 1 >b.txt && printf 123 >d/c.txt && touch d/sub/e.txt && touch -d 2020-01-01 b.txt && touch -d 2020-01-03 a.txt && touch -d 2020-01-02 d/c.txt && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
Type "ls -R" Sleep 300ms Enter Sleep 1s
Type "echo **/*.txt" Sleep 300ms Enter Sleep 1s
Type "echo *(/)" Sleep 300ms Enter Sleep 1s
Type "echo *(.)" Sleep 300ms Enter Sleep 1s
Type "echo *(.om[1,2])" Sleep 300ms Enter Sleep 1s
Type "echo **/*(.oL)" Sleep 300ms Enter Sleep 1s
Type "echo none* end" Sleep 300ms Enter Sleep 1s
Type "shopt -s nullglob" Sleep 300ms Enter Sleep 600ms
Type "echo none* end" Sleep 300ms Enter Sleep 1s
Type "shopt -u nullglob; echo none*(N) end" Sleep 300ms Enter Sleep 1s
Type "echo *(y)" Sleep 300ms Enter Sleep 1s
Type "echo still here, status $?" Sleep 300ms Enter Sleep 1s
Type "set -o posix" Sleep 300ms Enter Sleep 600ms
Type "echo **/*.txt" Sleep 300ms Enter Sleep 1s
Type "set +o posix; echo **/*.txt" Sleep 300ms Enter Sleep 1500ms
Ctrl+D Sleep 1s

Hide
Type `cd /` Enter
