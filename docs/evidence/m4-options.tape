# Evidence for PR 37 (M4 Z2 options): setopt, AUTO_CD, parameter flags and print. Record: docs/evidence/record.sh m4-options

Output target/evidence/m4-options.gif
Output target/evidence/m4-options.txt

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
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
Type "setopt AUTO_CD" Sleep 300ms Enter Sleep 600ms
Type "setopt" Sleep 300ms Enter Sleep 1200ms
Type "/usr" Sleep 300ms Enter Sleep 800ms
Type "pwd" Sleep 300ms Enter Sleep 800ms
Type "/ < /nonexistent" Sleep 300ms Enter Sleep 1200ms
Type "pwd" Sleep 300ms Enter Sleep 800ms
Type "setopt nosuchoption" Sleep 300ms Enter Sleep 1200ms
Type "clear" Sleep 300ms Enter Sleep 600ms
Type "a=('a b' c 'd e')" Sleep 300ms Enter Sleep 600ms
Type "print -l ${(U)a}" Sleep 300ms Enter Sleep 1s
Type "print ${(j:,:)a}" Sleep 300ms Enter Sleep 1s
Type "x='p,q,r'; print -l ${(s:,:)x}" Sleep 300ms Enter Sleep 1s
Type "print ${(q)a}" Sleep 300ms Enter Sleep 1s
Type "q=${(q)a}; print ${(Q)q}" Sleep 300ms Enter Sleep 1s
Type "print -P '%F{red}red%f %B%n%b %U%~%u'" Sleep 300ms Enter Sleep 1500ms
Type "print -l one two" Sleep 300ms Enter Sleep 1s
Type "bye=1" Sleep 300ms Ctrl+D Sleep 1500ms

Hide
Type `cd /` Enter
