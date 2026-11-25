# Evidence for 0058: a prompt row that fills the width, `type -a`, and the history names of `setopt`. Record: docs/evidence/record.sh fix-daily

Output target/evidence/fix-daily.gif
Output target/evidence/fix-daily.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 12ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && cd /tmp && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type `PS1=$(printf "%$(tput cols)s\n> " | tr ' ' x)` Sleep 300ms Enter Sleep 1s
Type "type -a sh" Sleep 300ms Enter Sleep 1s
Type "setopt SHARE_HISTORY HIST_IGNORE_DUPS; setopt" Sleep 300ms Enter Sleep 1s
Type "unsetopt sharehistory" Sleep 300ms Enter Sleep 1s
Ctrl+D Sleep 1s
