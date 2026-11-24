# Evidence for 0034 (Lua core): config.lua sets a variable and an alias and runs shell code; its error line prints file and line, and psh goes on. Record: docs/evidence/record.sh c1-lua

Output target/evidence/c1-lua.gif
Output target/evidence/c1-lua.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" HOME="$(mktemp -d)" && export XDG_CONFIG_HOME="$HOME/config" XDG_DATA_HOME="$HOME/data" && cd "$HOME" && mkdir -p config/pumice` Enter
Type `cat > config/pumice/config.lua <<'EOF'` Enter
Type `psh.var.GREETING = "hello from Lua"` Enter
Type `psh.alias("hi", "echo $GREETING")` Enter
Type `local status, out = psh.run("echo shell code; x=1")` Enter
Type `psh.env.RESULT = status .. " " .. out` Enter
Type `error("an error on line 5")` Enter
Type `psh.var.GREETING = "not reached"` Enter
Type `EOF` Enter
Type `clear` Enter
Show

Type "cat -n config/pumice/config.lua" Sleep 300ms Enter Sleep 800ms
Type "env -u PS1 psh" Sleep 300ms Enter Sleep 1200ms

# The variable and the alias from before the error are set, and psh goes on.
Type "hi" Sleep 300ms Enter Sleep 800ms
Type `echo "$RESULT x=$x"` Sleep 300ms Enter Sleep 800ms
Type `lua 'print(psh.var.GREETING, psh.api)'` Sleep 300ms Enter Sleep 800ms
Type `lua 'psh.var.PPID2 = {}'; echo "still here, status $?"` Sleep 300ms Enter Sleep 1s
Type `trap 'echo EXIT trap ran' EXIT; lua 'os.exit(3)'` Sleep 300ms Enter Sleep 1s
Type `echo "status $?"` Sleep 300ms Enter Sleep 1500ms

Hide
Type `cd /` Enter
