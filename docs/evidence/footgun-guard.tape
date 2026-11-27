# Evidence for psh-0tq.3: a refusal of a fake `rm` in an interactive shell, `unguarded`, and the JSON line of `--agent`. Record: docs/evidence/record.sh footgun-guard

Output target/evidence/footgun-guard.gif
Output target/evidence/footgun-guard.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 12ms

# `rm` is a fake that prints its arguments, and `PATH` has only it and psh. The refused form,
# `--no-preserve-root` on a file that does not exist, removes nothing also with a real `rm`.
Hide
Type `repo=$PWD && d=$(mktemp -d) && cd "$d" && printf '#!/bin/sh\necho "fake rm: $*"\n' >rm && chmod +x rm && clear` Enter
Show

Type `env -u PS1 PATH="$d:$repo/target/debug" psh` Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
Type "command -v rm" Sleep 300ms Enter Sleep 1s
Type "rm --no-preserve-root x" Sleep 300ms Enter Sleep 1500ms
Type "unguarded rm --no-preserve-root x" Sleep 300ms Enter Sleep 1500ms
# The error case in JSON: the agent shell ends at the refusal.
Type `psh --agent -c 'rm --no-preserve-root x; echo no'; echo "status $?"` Sleep 300ms Enter Sleep 2s
Ctrl+D Sleep 1s

Hide
Type `cd / && rm -rf "${d:?}"` Enter Sleep 500ms
