# Evidence for M4 K3c: bash-completion 2.16 loads and completes, `type -t`, and one error. Record: docs/evidence/record.sh m4-bashcomp
# Needs PUMICE_BASH_COMPLETION (nix develop).

Output target/evidence/m4-bashcomp.gif
Output target/evidence/m4-bashcomp.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 12ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && d=$(mktemp -d) && cd "$d" && mkdir docs downloads && >data && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
Type '. "$PUMICE_BASH_COMPLETION/bash_completion"' Sleep 300ms Enter Sleep 1500ms
Type "complete -p | wc -l" Sleep 300ms Enter Sleep 1s
Type "ls --col" Sleep 300ms Tab Sleep 1500ms
Ctrl+U Sleep 500ms
Type "cd d" Sleep 300ms Tab Sleep 1500ms
Ctrl+U Sleep 500ms
Type "type -t cd" Sleep 300ms Enter Sleep 1s
Type `bind -x '"\C-t": clear'` Sleep 300ms Enter Sleep 1500ms
Ctrl+D Sleep 1s

Hide
Type `cd / && rm -rf "${d:?}"` Enter Sleep 500ms
