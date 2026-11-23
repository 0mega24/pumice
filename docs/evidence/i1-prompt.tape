# Evidence for PR 5 (I1 Prompt): an interactive psh session. Record: docs/evidence/record.sh i1-prompt

Output target/evidence/i1-prompt.gif
Output target/evidence/i1-prompt.txt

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
Type "echo default prompt" Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
Type "echo $-" Sleep 300ms Enter Sleep 800ms
Type "for i in 1 2" Sleep 300ms Enter Sleep 600ms
Type `do echo "n=$i"; done` Sleep 300ms Enter Sleep 1s
Type "echo ${nope?not set}" Sleep 300ms Enter Sleep 800ms
Type "echo still here, status $?" Sleep 300ms Enter Sleep 1s
Type "sleep 10" Sleep 300ms Enter Sleep 800ms Ctrl+C Sleep 800ms
Type "echo $?" Sleep 300ms Enter Sleep 800ms
Type "echo this line is dropped" Sleep 500ms Ctrl+C Sleep 800ms
Type "echo bye" Sleep 300ms Enter Sleep 600ms Ctrl+D Sleep 1500ms

Hide
Type `cd /` Enter
