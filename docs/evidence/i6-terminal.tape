# Evidence for I6 (history import): old bash history comes in and Up recalls it. Record: docs/evidence/record.sh i6-terminal

Output target/evidence/i6-terminal.gif
Output target/evidence/i6-terminal.txt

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
Type `printf '#1700000000\necho from bash\n#1700000060\nls -l /tmp\n' > .bash_history && clear` Enter
Show

# The import adds the two lines; a second run adds none.
Type `psh -c "history import bash"` Sleep 300ms Enter Sleep 1s
Type `psh -c "history import bash"` Sleep 300ms Enter Sleep 1s

# The error case: a name that is not a shell.
Type `psh -c "history import nushell"` Sleep 300ms Enter Sleep 1s

# A new psh recalls the imported lines, newest first.
Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Up Sleep 800ms
Up Sleep 800ms
Ctrl+C Sleep 500ms
Ctrl+D Sleep 1500ms

Hide
Type `cd /` Enter
