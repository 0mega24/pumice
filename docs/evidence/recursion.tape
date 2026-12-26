# Evidence for 0062: endless recursion is an error. The prompt goes on, a script runs its EXIT trap, FUNCNEST sets a limit.
# The new HOME keeps the history of the user out of the suggestions. Record: docs/evidence/record.sh recursion

Output target/evidence/recursion.gif
Output target/evidence/recursion.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && cd "$(mktemp -d)" && export HOME="$PWD" && clear` Enter
Show

Type "env -u PS1 psh --pure" Sleep 300ms Enter Sleep 800ms
Type "f() { f; }" Sleep 300ms Enter Sleep 600ms
Type "f; echo not reached" Sleep 300ms Enter Sleep 1500ms
Type "echo still here, status $?" Sleep 300ms Enter Sleep 1500ms
Type `echo 'trap "echo clean up" EXIT; f() { eval f; }; f; echo no' >s` Sleep 300ms Enter Sleep 800ms
Type "psh s; echo status $?" Sleep 300ms Enter Sleep 2s
Type "FUNCNEST=50" Sleep 300ms Enter Sleep 600ms
Type "n() { [ $1 = 1 ] || n $(($1 - 1)); }" Sleep 300ms Enter Sleep 600ms
Type "n 50; echo 50 levels, status $?" Sleep 300ms Enter Sleep 1200ms
Type "n 51" Sleep 300ms Enter Sleep 2500ms

Hide
Type "exit" Enter
Type `cd /` Enter
