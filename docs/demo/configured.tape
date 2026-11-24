# Records docs/demo/configured.gif: psh with a config.lua (starship, zoxide, an abbreviation, a
# completion spec) and the specs that ship in psh.
# Run from the repo root: make build && nix shell nixpkgs#vhs nixpkgs#starship nixpkgs#zoxide -c vhs docs/demo/configured.tape
# Needs a monospace font that fontconfig finds (JetBrains Mono); without one, letters spread out.

Output docs/demo/configured.gif

Set Shell "bash"
Set FontSize 26
Set LineHeight 1.0
Set Width 1120
Set Height 720
Set Padding 28
# Colors from the author's Ghostty config.
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" HOME="$(mktemp -d)" && export XDG_CONFIG_HOME="$HOME/.config" XDG_DATA_HOME="$HOME/data" && mkdir -p "$XDG_CONFIG_HOME/pumice" "$HOME/projects/pumice" "$HOME/notes" && cd "$HOME/projects/pumice"` Enter
Type `git init -q -b main && git -c user.name=demo -c user.email=demo@example.invalid commit -q --allow-empty -m "first commit" && git branch feature-menu && git branch feature-plugins` Enter
Type `printf '%s\n' 'format = "$directory$git_branch$character"' > "$XDG_CONFIG_HOME/starship.toml"` Enter
Type `printf '%s\n' 'psh.use("starship")' 'psh.use("zoxide")' 'psh.abbr("gco", "git checkout")' 'psh.complete("deploy", { flags = { { short = "n", long = "dry-run", desc = "Show what would run" }, { short = "v", long = "verbose", desc = "Say more" } } })' > "$XDG_CONFIG_HOME/pumice/config.lua"` Enter
Type `cd ~/notes && zoxide add "$HOME/projects/pumice" && cd ~ && clear` Enter
Type "psh" Enter
Sleep 1500ms
Show

# A completion spec from config.lua: one entry per flag, with its description.
Type "deploy -" Sleep 400ms Tab Sleep 1500ms
Ctrl+U Sleep 400ms

# zoxide: jump by a part of the name; the starship prompt follows.
Type "z pum" Sleep 400ms Enter Sleep 1200ms

# An abbreviation expands at Space; the git spec that ships in psh lists the branches.
Type "gco " Sleep 800ms
Type "fe" Sleep 400ms Tab Sleep 1500ms
Tab Sleep 700ms Enter Sleep 700ms Enter Sleep 1500ms

Sleep 1500ms
