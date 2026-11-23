# Evidence for I5 (highlighting, suggestion, completion). Record: docs/evidence/record.sh i5-highlight

Output target/evidence/i5-highlight.gif
Output target/evidence/i5-highlight.txt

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
Type `mkdir docs && touch docs/readme.txt docs/notes.txt && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms

# An unknown command is red, a known one green, a keyword blue, a quote yellow.
Type "zzqq" Sleep 900ms Ctrl+U
Type "echo 'two words' $HOME" Sleep 1200ms Enter Sleep 800ms
Type "if" Sleep 700ms Ctrl+C Sleep 400ms

# The suggestion comes from history; Right takes it.
Type "echo hello" Enter Sleep 700ms
Type "echo he" Sleep 900ms Right Sleep 900ms Enter Sleep 800ms

# Tab completes a command, a folder, a file in it, and lists many matches.
Type "is-inter" Tab Sleep 900ms Ctrl+C Sleep 400ms
Type "ls do" Tab Sleep 700ms Type "rea" Tab Sleep 900ms Enter Sleep 800ms
Type "ls docs/" Tab Sleep 400ms Tab Sleep 1200ms Ctrl+C Sleep 400ms
Ctrl+D Sleep 1500ms

Hide
Type `cd /` Enter
