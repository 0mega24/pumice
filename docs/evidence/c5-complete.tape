# Evidence for 0039 (completion): specs from config.lua and from psh, the menu with descriptions, and an error of a completion function. Record: docs/evidence/record.sh c5-complete

Output target/evidence/c5-complete.gif
Output target/evidence/c5-complete.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" HOME=/tmp/psh-c5-complete && export XDG_CONFIG_HOME="$HOME/config" XDG_DATA_HOME="$HOME/data" && mkdir -p "$HOME/config/pumice" && cd "$HOME"` Enter
Type `git init -q -b main && git -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m "first commit" && git branch feature-menu && git branch feature-specs` Enter
Type `printf 'build: ## Compile\n\ntest: build ## Run the tests\n' > Makefile` Enter
Type `cat > config/pumice/config.lua <<'EOF'` Enter
Type `psh.complete("deploy", {` Enter
Type `  flags = { { short = "v", long = "verbose", desc = "Be verbose" } },` Enter
Type `  subcommands = { start = { desc = "Start it", args = { "two words", "web" }, files = false } },` Enter
Type `})` Enter
Type `psh.complete("broken", { args = function() error("boom") end })` Enter
Type `EOF` Enter
Type `clear` Enter
Show

Type "cat -n config/pumice/config.lua" Sleep 300ms Enter Sleep 800ms
Type "env -u PS1 psh" Sleep 300ms Enter Sleep 1200ms

# A flag and a subcommand of the user's spec; a word with a space is quoted.
Type "deploy -" Tab Sleep 1200ms Ctrl+U
Type "deploy st" Tab Sleep 500ms Type " tw" Tab Sleep 1s Ctrl+U

# The specs that ship in psh: Tab moves, Enter takes one, Escape closes the menu.
Type "make " Tab Sleep 1s Tab Sleep 600ms Tab Sleep 600ms Enter Sleep 700ms Ctrl+U
Type "git checkout fe" Tab Sleep 1s Tab Sleep 600ms Tab Sleep 600ms Shift+Tab Sleep 600ms Enter Sleep 700ms Ctrl+U
Type "git st" Tab Sleep 1s Escape Sleep 600ms Ctrl+U

# An error of a function shows its place, and the line stays.
Type "broken " Tab Sleep 1500ms Ctrl+U

Hide
Ctrl+D Sleep 500ms
Type `cd / && rm -rf /tmp/psh-c5-complete` Enter Sleep 500ms
