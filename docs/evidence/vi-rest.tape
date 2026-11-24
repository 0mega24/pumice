# Evidence for 0033 (vi r, ~, ., n and v). v runs `sed -i` as the editor. Record: docs/evidence/record.sh vi-rest

Output target/evidence/vi-rest.gif
Output target/evidence/vi-rest.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" HOME="$(mktemp -d)" && export XDG_DATA_HOME="$HOME/data" && cd "$HOME"` Enter
Type `clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "set -o vi; VISUAL='sed -i s/EDIT/edited/'" Enter Sleep 600ms

# r changes a character; ~ the case, with a count.
Type "echo xne two three" Sleep 500ms
Escape Sleep 400ms Type "0w" Sleep 400ms Type "ro" Sleep 700ms Type "w" Sleep 400ms Type "3~" Sleep 700ms
Enter Sleep 800ms

# cw puts in a word, and . does it again on the next ones.
Type "echo a b c" Sleep 400ms
Escape Sleep 400ms Type "0wcwWORD" Sleep 400ms Escape Sleep 400ms Type "w." Sleep 700ms Type "w." Sleep 700ms
Enter Sleep 800ms

# / finds the newest line with the text, n the one before it, N goes forward again.
Escape Sleep 400ms Type "/echo" Sleep 500ms Enter Sleep 700ms Type "n" Sleep 900ms Type "N" Sleep 900ms
Enter Sleep 800ms

# v gives the line to the editor (VISUAL) and runs the result.
Type "echo EDIT" Sleep 500ms Escape Sleep 400ms Type "v" Sleep 1500ms
Type "fc -ln" Enter Sleep 1s
Ctrl+D Sleep 1500ms

Hide
Type `cd /` Enter
