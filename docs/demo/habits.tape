# Records docs/demo/habits.gif: bash and zsh syntax in psh, and the unmodified bash-completion.
# Run from the repo root in the dev shell (it sets PUMICE_BASH_COMPLETION):
#   make build && nix develop -c nix shell nixpkgs#vhs -c vhs docs/demo/habits.tape
# Needs a monospace font that fontconfig finds (JetBrains Mono); without one, letters spread out.

Output docs/demo/habits.gif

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
Type `d=$(mktemp -d) && export PATH="$PWD/target/debug:$PATH" HOME="$d" && cd "$d" && mkdir -p src/lex && for f in main lib lex/token lex/span; do touch "src/$f.rs"; sleep 0.05; done` Enter
Type `printf '%s\n' '. "$PUMICE_BASH_COMPLETION/bash_completion"' "PS1='psh> '" > .pshrc && clear` Enter
Type "psh" Enter
Sleep 1500ms
Type "clear" Enter
Sleep 500ms
Show

# bash: an array, [[ =~ ]] with BASH_REMATCH, and a replace in an expansion.
Type `v=(1.2.3 2.0.1); [[ ${v[1]} =~ ^([0-9]+) ]] && echo ${BASH_REMATCH[1]} ${v[0]//./-}` Sleep 400ms Enter Sleep 1500ms

# zsh: a recursive glob with qualifiers: plain files, newest first, the first three.
Type `print -l **/*.rs(.om[1,3])` Sleep 400ms Enter Sleep 1500ms

# The unmodified bash-completion 2.16, loaded from .pshrc, completes in the menu.
Type "ls --col" Sleep 400ms Tab Sleep 1800ms
Ctrl+U Sleep 400ms
Type "cd sr" Sleep 400ms Tab Sleep 1500ms
Ctrl+U Sleep 1500ms

Ctrl+D
Hide
Type `cd / && rm -rf "${d:?}"` Enter
