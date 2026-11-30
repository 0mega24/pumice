# The IPC socket: an interactive psh above, a second shell that asks it below. Record: docs/evidence/record.sh ipc-socket

Output target/evidence/ipc-socket.gif
Output target/evidence/ipc-socket.txt

Set Shell "bash"
Set FontSize 22
Set LineHeight 1.0
Set Width 1120
Set Height 900
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && nix shell nixpkgs#socat nixpkgs#tmux` Enter Sleep 15s
Type `d=$(mktemp -d) && cd "$d" && mkdir -m 700 run && export HOME=$d XDG_RUNTIME_DIR=$d/run && unset PS1 TMUX && echo 'PS1="second> "' >rc && clear` Enter
Type `tmux -f /dev/null -S "$d/tmux" new-session "env -u PS1 psh" \; set status off \; split-window -v -l 65% "bash --rcfile rc" \; select-pane -U` Enter Sleep 2s
Show

Type "sleep 60 &" Sleep 300ms Enter Sleep 800ms
Type "false" Sleep 300ms Enter Sleep 800ms
Ctrl+B Down Sleep 500ms
Type "stat -c '%A %n' run/pumice run/pumice/*" Sleep 300ms Enter Sleep 1500ms
Type `q() { echo "$1" | socat -t2 - UNIX-CONNECT:"$(echo run/pumice/*.sock)"; }` Sleep 300ms Enter Sleep 800ms
Type `q '{"id":1,"op":"query"}'` Sleep 300ms Enter Sleep 3500ms
Type `q '{"id":2,"op":"reload"}'` Sleep 300ms Enter Sleep 3500ms
Type "# while the shell runs a command, it does not answer" Enter Sleep 500ms
Ctrl+B Up Sleep 300ms
Type "sleep 10" Sleep 300ms Enter Sleep 300ms
Ctrl+B Down Sleep 300ms
Type `q '{"id":3,"op":"query"}'; echo "socat ended with no reply"` Sleep 300ms Enter Sleep 5s
Type "# the socket goes with its shell" Enter Sleep 500ms
Ctrl+B Up Sleep 300ms
Type "exit" Sleep 300ms Enter Sleep 4s
Type "ls -A run/pumice | wc -l" Sleep 300ms Enter Sleep 2500ms

Hide
Type "exit" Enter Sleep 1s
Type `cd / && rm -rf "${d:?}"` Enter Sleep 1s
