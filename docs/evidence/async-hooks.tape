# Evidence for 0046 (psh.async and the time limit of hooks). Record: docs/evidence/record.sh async-hooks

Output target/evidence/async-hooks.gif
Output target/evidence/async-hooks.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" HOME="$(mktemp -d)" && export XDG_DATA_HOME="$HOME/data" XDG_CONFIG_HOME="$HOME/config" && cd "$HOME" && mkdir -p bin proj config/pumice` Enter
# A fake direnv that takes 0.8 s in the folder proj.
Type `printf '#!/bin/sh\n[ "${PWD##*/}" = proj ] || exit 0\nsleep 0.8; echo "direnv: loading" >&2; echo "{\\"PROJECT\\":\\"pumice\\"}"\n' >bin/direnv && chmod +x bin/direnv && export PATH="$HOME/bin:$PATH"` Enter
Type `echo "psh.use('direnv')" >config/pumice/config.lua; clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms

# The prompt comes at once; direnv answers later.
Type "cd proj" Sleep 400ms Enter Sleep 2s

# A command typed at once waits for it, so it sees the variable.
Type "unset PROJECT; cd ." Enter Sleep 100ms Type@5ms "echo project=$PROJECT" Enter Sleep 2s

# A sync hook that does not end is stopped after 1 s.
Type `lua "psh.hook('cd', function() psh.run('sleep 30') end)"` Sleep 400ms Enter Sleep 800ms
Type "cd .. && echo the line goes on" Sleep 400ms Enter Sleep 2500ms
Ctrl+D Sleep 1500ms

Hide
Type `cd /` Enter
