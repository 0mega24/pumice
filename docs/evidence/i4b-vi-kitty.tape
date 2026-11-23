# Evidence for I4b (vi keymap). vhs has no kitty protocol: that part is shown by the pty test. Record: docs/evidence/record.sh i4b-vi-kitty

Output target/evidence/i4b-vi-kitty.gif
Output target/evidence/i4b-vi-kitty.txt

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
Type "set -o vi" Enter Sleep 600ms

# cw: change a word. Esc, b b to the first word, cw, new text, Esc.
Type "echo one two three" Sleep 500ms
Escape Sleep 400ms Type "bb" Sleep 400ms Type "cw" Sleep 400ms Type "ONE" Sleep 400ms Escape Sleep 600ms
# dw, then u brings the word back; x deletes a character and P puts it back.
Type "bdw" Sleep 700ms Type "u" Sleep 700ms Type "wx" Sleep 600ms Type "P" Sleep 800ms
Enter Sleep 800ms

# k and j walk the history.
Type "echo history" Enter Sleep 600ms
Escape Type "k" Sleep 700ms Type "k" Sleep 700ms Type "j" Sleep 700ms
Ctrl+C Sleep 500ms

# Back to emacs: Alt-B moves a word.
Type "set -o emacs" Enter Sleep 600ms
Type "echo emacs again" Sleep 400ms Alt+B Sleep 500ms Type "X" Sleep 600ms Enter Sleep 800ms
Ctrl+D Sleep 1500ms

Hide
Type `cd /` Enter
