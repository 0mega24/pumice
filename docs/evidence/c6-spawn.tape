# Evidence for 0042 (psh.spawn): config.lua starts a helper program, calls it with a nested table and gets the table back; a helper that answers with an error and a program with a / in its name raise Lua errors. Record: docs/evidence/record.sh c6-spawn

Output target/evidence/c6-spawn.gif
Output target/evidence/c6-spawn.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" HOME="$(mktemp -d)" && export XDG_CONFIG_HOME="$HOME/config" && cd "$HOME" && mkdir -p config/pumice bin && PATH="$HOME/bin:$PATH"` Enter
Type `cat > bin/upper <<'EOF'` Enter
Type `#!/bin/sh` Enter
Type `while read l; do i=${l#*\"id\":}; i=${i%%,*}; p=${l#*\"params\":}; p=${p%\}}` Enter
Type `  echo "{\"id\":$i,\"result\":$(echo "$p" | tr a-z A-Z)}"; done` Enter
Type `EOF` Enter
Type `chmod +x bin/upper` Enter
Type `cat > config/pumice/config.lua <<'EOF'` Enter
Type `local h = psh.spawn { "upper" }` Enter
Type `local r = h:call("shout", { word = "hello", list = { 1, 2 } })` Enter
Type `psh.var.OUT = r.WORD .. " " .. r.LIST[2]` Enter
Type `h:close()` Enter
Type `EOF` Enter
Type `clear` Enter
Show

Type "cat -n config/pumice/config.lua" Sleep 300ms Enter Sleep 1500ms
Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms

# The helper answered with the table in capitals.
Type "echo $OUT" Sleep 500ms Enter Sleep 1500ms

# A name with a slash is an error; so is a call on a closed handle.
Type `lua 'psh.spawn { "bin/upper" }'` Sleep 500ms Enter Sleep 1500ms
Type `lua 'local h = psh.spawn { "upper" }; h:close(); h:call("x")'` Sleep 500ms Enter Sleep 2s

Hide
Type `cd /` Enter
