# Evidence for M4 K3a: extended patterns in a glob, `case`, `[[ ]]` and `${v%%pattern}`, and posix mode. Record: docs/evidence/record.sh m4-extglob

Output target/evidence/m4-extglob.gif
Output target/evidence/m4-extglob.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 12ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && mkdir -p /tmp/psh-m4-extglob && cd /tmp/psh-m4-extglob && touch a.c b.c a.h notes.md && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
Type "echo !(*.h|*.md)" Sleep 300ms Enter Sleep 1s
Type "shopt -s extglob" Sleep 300ms Enter Sleep 600ms
Type "echo !(*.h|*.md)" Sleep 300ms Enter Sleep 1s
Type "case a.h in *.@(c|h)) echo source;; esac" Sleep 300ms Enter Sleep 1s
Type "[[ no-color == ?(no-)color ]] && echo flag" Sleep 300ms Enter Sleep 1s
Type `v='tail   '; echo "[${v%%+( )}]"` Sleep 300ms Enter Sleep 1s
Type "psh --posix -c 'echo @(a|b)'" Sleep 300ms Enter Sleep 1s
Ctrl+D Sleep 1s

Hide
Type `cd / && rm -rf /tmp/psh-m4-extglob` Enter Sleep 500ms
