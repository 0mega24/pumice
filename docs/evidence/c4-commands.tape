# Evidence for 0038 (C4): a Lua command with stdin and status, an abbreviation, `doc`, and a command that errors. Record: docs/evidence/record.sh c4-commands

Output target/evidence/c4-commands.gif
Output target/evidence/c4-commands.txt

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
Type `psh.command("shout", function(args) io.write(io.read("a"):upper(), table.concat(args, ","), "\n") return 3 end, { desc = "upper-case stdin" })` Enter
Type `psh.command("bad", function() error("it broke") end)` Enter
Type `psh.abbr("gs", "echo status")` Enter
Type `EOF` Enter
Type `clear` Enter
Show

Type "cat -n config/pumice/config.lua" Sleep 300ms Enter Sleep 800ms
Type "env -u PS1 psh" Sleep 300ms Enter Sleep 1200ms

Type "echo hello | shout a b; echo status $?" Sleep 300ms Enter Sleep 1s
Type "gs now" Sleep 600ms Type " " Sleep 600ms Enter Sleep 1s
Type "doc" Sleep 300ms Enter Sleep 800ms
Type "bad; echo status $?" Sleep 300ms Enter Sleep 1500ms

Hide
Type `cd /` Enter
