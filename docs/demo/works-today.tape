# Records docs/demo/works-today.gif with the real psh from target/debug.
# Run from the repo root: make build && nix shell nixpkgs#vhs -c vhs docs/demo/works-today.tape
# Needs a monospace font that fontconfig finds (JetBrains Mono); without one, letters spread out.

Output docs/demo/works-today.gif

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
Type `export PATH="$PWD/target/debug:$PATH" && d=$(mktemp -d) && mkdir "$d/demo" && cd "$d/demo"` Enter
Type `PS1='\[\e[1;94m\]\W \[\e[1;97m\]$\[\e[0m\] '`  Enter
Type `printf 'c\nb\na\n' > names.txt && clear` Enter
Show
Type `psh -c 'for f in a b c; do echo "$f=$((n += 1))"; done'` Sleep 400ms Enter Sleep 1200ms
Type `psh -c 'f=pkg.tar.gz; echo "${f%%.*} ${f#*.} ${#f}"'` Sleep 400ms Enter Sleep 1200ms
Type `psh -c 'hi() { echo "hi, ${1:-you}"; }; hi world; hi'` Sleep 400ms Enter Sleep 1200ms
Type `psh -c 'trap "echo bye" EXIT; sort names.txt | head -n 1'` Sleep 400ms Enter Sleep 1200ms
Type `printf 'echo "$(wc -l < names.txt) names"\n' | psh` Sleep 400ms Enter Sleep 1200ms
Type `psh -c 'set -u; echo "$nope"'; echo "status $?"` Sleep 400ms Enter Sleep 3s
Hide
Type `cd / && rm -rf "$d"` Enter
