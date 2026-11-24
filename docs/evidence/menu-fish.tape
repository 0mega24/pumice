# Evidence for 0040 (menu in the fish style): one entry for the forms of a flag, the typed part bold and underlined, the description in parentheses, the chosen match reversed, a theme with new colors, and an error of a spec. Record: docs/evidence/record.sh menu-fish

Output target/evidence/menu-fish.gif
Output target/evidence/menu-fish.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" HOME=/tmp/psh-menu-fish && export XDG_CONFIG_HOME="$HOME/config" XDG_DATA_HOME="$HOME/data" && mkdir -p "$HOME/config/pumice" && cd "$HOME"` Enter
Type `cat > config/pumice/config.lua <<'EOF'` Enter
Type `psh.complete("deploy", {` Enter
Type `  files = false,` Enter
Type `  flags = { { short = "n", long = "dry-run", desc = "Show what would run" }, { short = "v", long = "verbose", desc = "Be verbose" } },` Enter
Type `})` Enter
Type `psh.complete("broken", { args = function() error("boom") end })` Enter
Type `EOF` Enter
Type `clear` Enter
Show

Type "cat -n config/pumice/config.lua" Sleep 300ms Enter Sleep 800ms
Type "env -u PS1 psh" Sleep 300ms Enter Sleep 1200ms

# After one dash: both forms of a flag are one entry, and Tab takes the first form.
Type "deploy -" Tab Sleep 1200ms Tab Sleep 600ms Enter Sleep 700ms Ctrl+U
# After two dashes: only the long forms.
Type "deploy --" Tab Sleep 1200ms Ctrl+U

# A theme with other colors for the description and the chosen match.
Type `lua 'psh.theme { description = "\27[35m", chosen = "\27[4m" }'` Enter Sleep 500ms
Type "deploy -" Tab Sleep 800ms Tab Sleep 1200ms Ctrl+U

# An error of a function shows its place, and the line stays.
Type "broken " Tab Sleep 1500ms Ctrl+U

Hide
Ctrl+D Sleep 500ms
Type `cd / && rm -rf /tmp/psh-menu-fish` Enter Sleep 500ms
