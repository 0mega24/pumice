# Evidence for 0046 (port fixes): with `alias cd=z`, z still jumps; z - goes back; a pre_exec hook gets the line as typed; psh.use finds a program that .pshrc puts on PATH; a syntax error in a sourced file names the file. Record: docs/evidence/record.sh port-fixes

Output target/evidence/port-fixes.gif
Output target/evidence/port-fixes.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" HOME="$(mktemp -d)" && export XDG_CONFIG_HOME="$HOME/config" && cd "$HOME" && mkdir -p config/pumice late projects/pumice` Enter
Type `printf '#!/bin/sh\ntest "$1" = query && echo "$HOME/projects/pumice"\nexit 0\n' > late/zoxide && chmod +x late/zoxide` Enter
Type `printf 'PATH=$HOME/late:$PATH\n' > .pshrc` Enter
Type `printf "psh.use('zoxide')\npsh.hook('pre_exec', function(c) io.stderr:write('pre: ', c, '\\\\n') end)\n" > config/pumice/config.lua` Enter
Type `printf 'a=(1 2)\n' > bad.sh` Enter
Type `clear` Enter
Show

# zoxide is only on the PATH of .pshrc; the hook shows the line as typed, not the alias value.
Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "alias cd=z" Sleep 300ms Enter Sleep 400ms
Type "alias ll='echo hi'" Sleep 300ms Enter Sleep 400ms
Type "ll a" Sleep 300ms Enter Sleep 600ms

# z still jumps with the alias, and z - goes back.
Type "z pumice" Sleep 300ms Enter Sleep 600ms
Type "pwd" Sleep 300ms Enter Sleep 600ms
Type "z -" Sleep 300ms Enter Sleep 600ms
Type "pwd" Sleep 300ms Enter Sleep 1s

# Error case: the syntax error names the file.
Type ". ./bad.sh" Sleep 300ms Enter Sleep 2s

Hide
Type `cd /` Enter
