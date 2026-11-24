# Evidence for posix-paren: `((` as two subshells in posix mode; `unset "$ref"` is data. Record: docs/evidence/record.sh posix-paren

Output target/evidence/posix-paren.gif
Output target/evidence/posix-paren.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" PS1='$ ' && cd "$(mktemp -d)" && clear` Enter
Show
Type "psh --posix" Sleep 300ms Enter Sleep 800ms
Type "((cat <<E))" Sleep 300ms Enter Sleep 300ms
Type "body" Sleep 300ms Enter Sleep 300ms
Type "E" Sleep 300ms Enter Sleep 1s
Type `s=$(printf '%400s' '' | tr ' ' '('); e=$(printf '%400s' '' | tr ' ' ')')` Sleep 300ms Enter Sleep 600ms
Type `eval "${s}echo x$e"` Sleep 300ms Enter Sleep 1200ms
Type "exit" Sleep 300ms Enter Sleep 800ms
Type "psh" Sleep 300ms Enter Sleep 800ms
Type "a=(1 2); ref='a[$(echo RAN >&2)]'" Sleep 300ms Enter Sleep 600ms
Type 'unset "$ref"' Sleep 300ms Enter Sleep 1500ms
Type "exit" Sleep 300ms Enter Sleep 1s


Hide
Type `cd /` Enter
