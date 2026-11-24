# Evidence for PR 38 (M4 tests and arithmetic): an interactive psh session.
# Record: docs/evidence/record.sh m4-tests

Output target/evidence/m4-tests.gif
Output target/evidence/m4-tests.txt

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
Type "PS1='> '" Sleep 300ms Enter Sleep 500ms

Type "[[ report.txt == *.txt && ! -e nosuch ]]; echo $?" Sleep 300ms Enter Sleep 1200ms
Type "[[ v12.7 =~ ^v([0-9]+)\.([0-9]+)$ ]] && echo ${BASH_REMATCH[@]}" Sleep 300ms Enter Sleep 1500ms
Type "((n = 3 * 4, n > 10)) && echo n=$n" Sleep 300ms Enter Sleep 1200ms
Type "for ((i = 0; i < 3; i++)); do echo $((2 ** i)); done" Sleep 300ms Enter Sleep 1500ms
Type "a=(5 6); ((a[1] += 10)); echo $((a[0] * a[1]))" Sleep 300ms Enter Sleep 1200ms
Type "sum='n + a[0]'; echo $((sum))" Sleep 300ms Enter Sleep 1200ms

# Errors: a bad expression, and data that is never run as code.
Type "((1 + )); echo status $?" Sleep 300ms Enter Sleep 1500ms
Type "bad='a[$(echo ran >&2)]'; ((bad)); echo status $?" Sleep 300ms Enter Sleep 2500ms
Ctrl+D Sleep 1s

Hide
Type `cd /` Enter
