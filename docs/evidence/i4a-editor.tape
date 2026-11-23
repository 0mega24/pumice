# Evidence for I4a (emacs keys, multi-line buffer, wide characters, Ctrl-L). Record: docs/evidence/record.sh i4a-editor

Output target/evidence/i4a-editor.gif
Output target/evidence/i4a-editor.txt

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

# Word moves (Alt-B, Alt-F), kill (Ctrl-K) and yank (Ctrl-Y).
Type "echo one two three" Sleep 500ms
Alt+B Sleep 400ms Alt+B Sleep 400ms Alt+F Sleep 400ms
Ctrl+K Sleep 600ms Ctrl+Y Ctrl+Y Sleep 800ms
Enter Sleep 800ms

# A command of two lines, recalled from history; Up moves inside it.
Type "if true" Enter Sleep 300ms Type "then echo yes" Enter Sleep 300ms Type "fi" Enter Sleep 800ms
Up Sleep 800ms Up Sleep 600ms Up Sleep 600ms
Ctrl+C Sleep 500ms

# A line with wide characters: the cursor stays right.
Type "echo 日本語 end" Sleep 500ms
Left Left Left Left Left Sleep 600ms
Type "X" Sleep 800ms
Enter Sleep 800ms

# Ctrl-L clears the screen and keeps the line.
Type "echo kept" Sleep 400ms Ctrl+L Sleep 1s
Enter Sleep 800ms

# The error case: Ctrl-Y with nothing killed after Ctrl-U of an empty line does nothing.
Ctrl+U Ctrl+Y Sleep 600ms Type "echo ok" Enter Sleep 800ms
Ctrl+D Sleep 1500ms

Hide
Type `cd /` Enter
