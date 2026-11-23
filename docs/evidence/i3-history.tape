# Evidence for I3 (history and startup files): two sessions that share history. Record: docs/evidence/record.sh i3-history

Output target/evidence/i3-history.gif
Output target/evidence/i3-history.txt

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
Type `printf 'echo pshrc loaded\nis-interactive || return\nalias hi="echo hello"\n' > .pshrc && clear` Enter
Show

# Session 1: ~/.pshrc loads before the first prompt, with its alias.
Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "echo one" Sleep 300ms Enter Sleep 800ms
Type "hi" Sleep 300ms Enter Sleep 800ms
Ctrl+D Sleep 800ms

# Session 2 starts with the lines of session 1: Up, Ctrl-R, fc -l.
Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Up Sleep 800ms
Ctrl+C Sleep 500ms
Ctrl+R Type "one" Sleep 1s Enter Sleep 800ms
Type "fc -l" Sleep 300ms Enter Sleep 1s

# The error case: no command starts with the word.
Type "fc -s zzz" Sleep 300ms Enter Sleep 1s
Ctrl+D Sleep 1500ms

Hide
Type `cd /` Enter
