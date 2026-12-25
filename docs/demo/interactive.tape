# Records docs/demo/interactive.gif with the real interactive psh from target/debug.
# Run from the repo root: make demos TAPES=docs/demo/interactive.tape
# Needs a monospace font that fontconfig finds (JetBrains Mono); without one, letters spread out.

Output docs/demo/interactive.gif

Set Shell "bash"
Set FontSize 26
Set LineHeight 1.0
Set Width 1120
Set Height 720
Set Padding 28
# Colors from the author's Ghostty config.
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export USER=you LOGNAME=you PATH="$PWD/target/demo:$PATH" HOME="$(mktemp -d /tmp/psh.XXXX)" && export XDG_DATA_HOME="$HOME/data" && mkdir -p "$HOME/demo/docs" "$HOME/demo/src" && cd "$HOME/demo"` Enter
Type `printf '%s\n' 'e=$(printf "\033"); PS1="$e[1;94m\${PWD##*/} $e[1;97m\$ $e[0m"' > ~/.pshrc` Enter
Type `printf 'echo hello from pumice\nls -F\n' > ~/.bash_history && psh -c 'history import bash' >/dev/null && PS1='\e[38;2;90;86;224m> \e[0m' && clear` Enter
Type "psh" Enter
Sleep 600ms
Show

# Highlighting: an unknown command is marked as you type, and fixed.
Type "ehco" Sleep 900ms
Backspace 4 Sleep 200ms
# Autosuggestion from history: Right takes it.
Type "ec" Sleep 1200ms
Right Sleep 600ms Enter Sleep 1000ms

# Tab completes a folder.
Type "cd d" Sleep 400ms Tab Sleep 900ms Enter Sleep 600ms
Type "cd .." Enter Sleep 600ms

# Job control: Ctrl-Z stops a job, fg brings it back, Ctrl-C ends it.
Type "sleep 60" Enter Sleep 900ms
Ctrl+Z Sleep 900ms
Type "jobs" Enter Sleep 900ms
Type "fg" Enter Sleep 900ms
Ctrl+C Sleep 900ms

# Ctrl-R searches the history.
Ctrl+R Sleep 300ms Type "ls" Sleep 1200ms Enter Sleep 1500ms

Hide
Ctrl+D
Type `cd /` Enter
