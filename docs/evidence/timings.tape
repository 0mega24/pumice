# Evidence for Snappy S2: `timings` with the plugins of the heavy bench config, a slow hook and its warning.
# Record, with the programs of the bench shell on PATH: nix develop .#bench -c docs/evidence/record.sh timings

Output target/evidence/timings.gif
Output target/evidence/timings.txt

Set Shell "bash"
Set FontSize 20
Set LineHeight 1.0
Set Width 1280
Set Height 960
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
# A scratch HOME with the heavy config of bench/configs, its plugins installed, and a slow `cd` hook.
Type `export PATH="$PWD/target/debug:$PATH" B="$PWD/bench/configs" && cd "$(mktemp -d -p /tmp)" && export HOME="$PWD" XDG_CONFIG_HOME="$PWD/config" XDG_DATA_HOME="$PWD/data" STARSHIP_CONFIG="$PWD/starship.toml"` Enter
Type `mkdir -p config/pumice && cp "$B/starship.toml" . && cp "$B/pshrc" .pshrc && cat "$B/config.lua" "$B/config-heavy.lua" > config/pumice/config.lua && cp -r "$B/plugins" src` Enter
Type `for d in src/*; do git -C $d init -q && git -C $d add . && git -C $d -c user.name=demo -c user.email=demo@example.invalid commit -qm demo && psh -c 'plugin add "file://$PWD/$0"' $d; done` Enter Sleep 3s
Type `echo 'psh.hook("cd", function() os.execute("sleep 0.08") end)' >> config/pumice/config.lua && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 2s
Type "timings" Sleep 300ms Enter Sleep 3s
Type "cd /tmp" Sleep 300ms Enter Sleep 2s
Type `cd "$HOME"` Sleep 300ms Enter Sleep 1s
Type "mark; timings" Sleep 300ms Enter Sleep 4s
Type "timings --all" Sleep 300ms Enter Sleep 2s

Hide
Type "exit" Enter
