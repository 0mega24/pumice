# Evidence for 0030: psh -i on a script file goes on after an error, fg gives the job the terminal, wait keeps a reported status once. Record: docs/evidence/record.sh m2-last

Output target/evidence/m2-last.gif
Output target/evidence/m2-last.txt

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
Type `printf 'readonly x=1\nx=2\necho the script goes on\n' > script && clear` Enter
Show

# An interactive shell reports the error in its script file and goes on.
Type "psh -i script" Sleep 300ms Enter Sleep 1s

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms

# fg gives a stopped job the terminal again.
Type `sh -c 'kill -s STOP $$; echo resumed'` Sleep 300ms Enter Sleep 800ms
Type "fg" Sleep 300ms Enter Sleep 1s

# The prompt reports the job; wait still gives its status, once.
Type `sh -c 'exit 17' & p=$!` Sleep 300ms Enter Sleep 800ms
Enter Sleep 800ms
Type `wait $p; echo "first wait: $?"` Sleep 300ms Enter Sleep 800ms
Type `wait $p; echo "second wait: $?"` Sleep 300ms Enter Sleep 1s
Ctrl+D Sleep 1500ms

Hide
Type `cd /` Enter
