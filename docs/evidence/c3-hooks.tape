# Evidence for 0037 (binds and hooks): a key bound to a Lua function that runs a program, a bound action, a hook on cd and post_exec, and a bad key with its file and line. Record: docs/evidence/record.sh c3-hooks

Output target/evidence/c3-hooks.gif
Output target/evidence/c3-hooks.txt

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
Type `psh.bind("ctrl-o", "UnixLineDiscard")` Enter
Type `psh.bind("ctrl-g", function() os.execute("date +%Y; echo from a program") end)` Enter
Type `psh.bind("alt-u", function(line, cursor) return (line:gsub("%w+$", string.upper)), cursor end)` Enter
Type `psh.hook("cd", function(old, new) io.stderr:write("cd hook: ", new, "\n") end)` Enter
Type `psh.hook("post_exec", function(cmd, status, took) if status ~= 0 then io.stderr:write(cmd, " failed: ", status, "\n") end end)` Enter
Type `psh.bind("ctrl-zz", "KillLine")` Enter
Type `EOF` Enter
Type `clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 1200ms

# The error case: the bad key names its file and line, and the rest of the file ran.
Type "echo typed Ctrl-G now" Sleep 300ms
Ctrl+G
Sleep 1s
Type " and alt-u" Sleep 300ms
Alt+U
Sleep 800ms
Enter Sleep 800ms
Type "cd /tmp" Sleep 300ms Enter Sleep 800ms
Type "false" Sleep 300ms Enter Sleep 1500ms

Hide
Type `cd /` Enter
