# psh --ctl: an interactive psh above, a second shell that changes it below. Record: docs/evidence/record.sh ipc-ctl

Output target/evidence/ipc-ctl.gif
Output target/evidence/ipc-ctl.txt

Set Shell "bash"
Set FontSize 22
Set LineHeight 1.0
Set Width 1120
Set Height 900
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && nix shell nixpkgs#tmux` Enter Sleep 15s
Type `d=$(mktemp -d) && cd "$d" && mkdir -p -m 700 run .config/pumice && export HOME=$d XDG_RUNTIME_DIR=$d/run && unset PS1 TMUX XDG_CONFIG_HOME` Enter
Type `echo 'psh.hook("ipc", function(name, data) print("hook: " .. name .. " " .. data) end)' >.config/pumice/config.lua` Enter
Type `echo 'PS1="second> "' >rc && clear` Enter
Type `tmux -f /dev/null -S "$d/tmux" new-session "env -u PS1 psh" \; set status off \; split-window -v -l 65% "bash --rcfile rc" \; select-pane -U` Enter Sleep 2s
Show

Type "readonly LOCKED=1" Sleep 300ms Enter Sleep 800ms
Ctrl+B Down Sleep 500ms
Type "psh --ctl query" Sleep 300ms Enter Sleep 2500ms
Type "psh --ctl set env GREETING hello" Sleep 300ms Enter Sleep 2500ms
Ctrl+B Up Sleep 300ms
Type "printenv GREETING" Sleep 300ms Enter Sleep 2s
Ctrl+B Down Sleep 300ms
Type "clear" Enter Sleep 500ms
Type `echo 'psh.prompt { left = "reloaded> " }' >>.config/pumice/config.lua` Sleep 300ms Enter Sleep 800ms
Type "psh --ctl reload lua" Sleep 300ms Enter Sleep 2500ms
Type "psh --ctl event build done" Sleep 300ms Enter Sleep 3s
Type "# an operation waits for the end of the command" Enter Sleep 800ms
Ctrl+B Up Sleep 300ms
Type `sleep 3; echo "during: $GREETING"` Sleep 300ms Enter Sleep 300ms
Ctrl+B Down Sleep 300ms
Type "psh --ctl set env GREETING later" Sleep 300ms Enter Sleep 4s
Ctrl+B Up Sleep 300ms
Type `echo "after: $GREETING"` Sleep 300ms Enter Sleep 2s
Ctrl+B Down Sleep 300ms
Type "clear" Enter Sleep 500ms
Type "# errors: a readonly variable, then no shell" Enter Sleep 800ms
Type `psh --ctl set var LOCKED 2; echo "status $?"` Sleep 300ms Enter Sleep 3s
Ctrl+B Up Sleep 300ms
Type "exit" Sleep 300ms Enter Sleep 2s
Type `psh --ctl query; echo "status $?"` Sleep 300ms Enter Sleep 4s

Hide
Type "exit" Enter Sleep 1s
Type `cd / && rm -rf "${d:?}"` Enter Sleep 1s
