# Records docs/demo/startup.gif: which startup file each mode reads, in which order, and `timings`.
# Run from the repo root in the dev shell. It needs the data feature, and test-hooks for the policy folder:
#   nix develop -c cargo build -p psh --features data,test-hooks --locked
#   nix develop -c nix shell nixpkgs#vhs -c vhs docs/demo/startup.tape
# Needs a monospace font that fontconfig finds (JetBrains Mono); without one, letters spread out.

Output docs/demo/startup.gif

Set Shell "bash"
Set FontSize 26
Set LineHeight 1.0
Set Width 1120
Set Height 720
Set Padding 28
# Colors from the author's Ghostty config.
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 30ms

Hide
Type `d=$(mktemp -d) && export USER=you LOGNAME=you PATH="$PWD/target/debug:$PATH" HOME="$d" XDG_CONFIG_HOME="$d/.config" && mkdir -p "$XDG_CONFIG_HOME/pumice" && cd "$d"` Enter
Type `echo 'echo "1  ~/.profile"' > .profile && echo 'print("2  config.lua")' > .config/pumice/config.lua` Enter
Type `printf '%s\n' 'echo "3  ~/.pshrc, above the guard"' 'case $- in *i*) ;; *) return ;; esac' 'echo "4  ~/.pshrc, below the guard"' "PS1='psh> '" > .pshrc` Enter
Type `PS1='$ ' && clear` Enter
Sleep 500ms
Show

# Three files: one line each says when it runs.
Type "tail -n +1 .profile .config/pumice/config.lua .pshrc" Sleep 400ms Enter Sleep 4s
Ctrl+L

# A script reads .pshrc up to the guard; a login script reads ~/.profile first.
Type "psh -c 'echo a script'" Sleep 300ms Enter Sleep 1500ms
Type "psh -l -c 'echo a login script'" Sleep 300ms Enter Sleep 2s
# --pure and --agent read no file at all.
Type "psh --pure -c 'echo pure'" Sleep 300ms Enter Sleep 1200ms
Type "psh --agent -c 'echo agent'" Sleep 300ms Enter Sleep 2s
Ctrl+L

# An interactive shell: config.lua, then all of .pshrc. timings shows where the start went.
Type "psh" Sleep 300ms Enter Sleep 1500ms
Type "timings" Sleep 300ms Enter Sleep 4s

Hide
Ctrl+D
Sleep 300ms
Type `cd / && rm -rf "${d:?}"` Enter
Sleep 300ms
