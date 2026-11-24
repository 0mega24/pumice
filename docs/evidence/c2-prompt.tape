# Evidence for 0036 (prompt): config.lua draws a left and a right prompt, a transient prompt, a theme and an async segment that fills in with no key typed; a segment that fails prints its file and line once, and the prompt is PS1. Record: docs/evidence/record.sh c2-prompt

Output target/evidence/c2-prompt.gif
Output target/evidence/c2-prompt.txt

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
Type `local function status()` Enter
Type `  return "[" .. select(2, psh.run("printf %s $?")) .. "] "` Enter
Type `end` Enter
Type `local slow = { async = { "sh", "-c", "sleep 1; echo main" },` Enter
Type `  placeholder = "...", render = function(out) return out:sub(1, 4) end }` Enter
Type `psh.prompt { left = { status, "\27[36m", slow, "\27[0m > " },` Enter
Type `  right = "right side", transient = "> " }` Enter
Type `psh.theme { command = "\27[35m", suggestion = "\27[33m" }` Enter
Type `EOF` Enter
Type `clear` Enter
Show

Type "cat -n config/pumice/config.lua" Sleep 300ms Enter Sleep 800ms
Type "env -u PS1 psh" Sleep 300ms Enter

# The placeholder is drawn at once; the text of the async segment comes with no key typed.
Sleep 500ms
Sleep 2s

# After Enter the line has the transient prompt; the next prompt shows the status.
Type "echo hello" Sleep 800ms Enter Sleep 1800ms
Type "(exit 3)" Sleep 500ms Enter Sleep 1800ms
Type "echo h" Sleep 1200ms Ctrl+U Sleep 300ms

# A segment that fails: its error once, then PS1.
Type `lua 'psh.prompt { left = function() error("bad segment") end }'` Sleep 500ms Enter Sleep 1500ms
Type "echo still here" Sleep 500ms Enter Sleep 1500ms

Hide
Type `cd /` Enter
