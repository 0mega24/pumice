# Evidence for 0043 (integrations): psh.use turns on zoxide (a fake program on PATH), so cd is added and z jumps to the answer of its query; a program that is not there changes nothing; a name that is no integration is a Lua error. Record: docs/evidence/record.sh c7-integrations

Output target/evidence/c7-integrations.gif
Output target/evidence/c7-integrations.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" HOME="$(mktemp -d)" && export XDG_CONFIG_HOME="$HOME/config" && cd "$HOME" && mkdir -p config/pumice bin projects/pumice && PATH="$HOME/bin:$PATH"` Enter
Type `cat > bin/zoxide <<'EOF'` Enter
Type `#!/bin/sh` Enter
Type `echo "zoxide $*" >> "$HOME/log"; test "$1" = query && echo "$HOME/projects/pumice"; exit 0` Enter
Type `EOF` Enter
Type `chmod +x bin/zoxide` Enter
Type `printf "psh.use('zoxide')\npsh.use('starship')\n" > config/pumice/config.lua` Enter
Type `clear` Enter
Show

# starship is not on PATH: psh.use gives no message. zoxide is a fake that logs its calls.
Type "cat config/pumice/config.lua" Sleep 300ms Enter Sleep 1500ms
Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms

# cd adds the folder; z asks zoxide and goes to its answer.
Type "cd /tmp" Sleep 300ms Enter Sleep 600ms
Type "z pumice" Sleep 300ms Enter Sleep 600ms
Type "pwd; cat ~/log" Sleep 300ms Enter Sleep 1500ms

# A name that is no integration is an error.
Type `lua "psh.use('nope')"` Sleep 500ms Enter Sleep 2s

Hide
Type `cd /` Enter
