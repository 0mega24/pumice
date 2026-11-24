# Evidence for 0044 (c7 compat): command-not-found gives a hint through a fake pkgfile, the not_found hook gets the arguments, Up on typed text visits only the matching lines, carapace gives matches with a description (a fake program), and a name that is no integration is a Lua error. Record: docs/evidence/record.sh c7-compat

Output target/evidence/c7-compat.gif
Output target/evidence/c7-compat.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" HOME="$(mktemp -d)" && export XDG_CONFIG_HOME="$HOME/config" && cd "$HOME" && mkdir -p config/pumice bin && PATH="$HOME/bin:$PATH"` Enter
Type `printf '#!/bin/sh\ncase "$3" in pkgdemo) echo extra/pkgdemo;; esac\n' > bin/pkgfile` Enter
Type `printf '#!/bin/sh\necho "{\\"values\\":[{\\"value\\":\\"alpha\\",\\"description\\":\\"First\\"},{\\"value\\":\\"ally\\",\\"description\\":\\"Second\\"}]}"\n' > bin/carapace` Enter
Type `chmod +x bin/pkgfile bin/carapace` Enter
Type `printf "psh.use('command-not-found')\npsh.use('carapace')\npsh.hook('not_found', function(name, args) print('not_found', name, #args) end)\n" > config/pumice/config.lua` Enter
Type `clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms

# A command that is not there: the message, the hook with its arguments, the hint of pkgfile.
Type "pkgdemo -d 5" Sleep 300ms Enter Sleep 1500ms

# Up on typed text visits only the lines that hold it.
Type "echo one" Sleep 300ms Enter Sleep 400ms
Type "echo two" Sleep 300ms Enter Sleep 400ms
Type "echo one again" Sleep 300ms Enter Sleep 400ms
Type "one" Sleep 400ms Up Sleep 800ms Up Sleep 800ms Down Sleep 800ms Down Sleep 800ms
Ctrl+U Sleep 300ms

# A command with no spec gets the matches of carapace, with descriptions.
Type "foo al" Sleep 300ms Tab Sleep 1500ms
Ctrl+U Sleep 300ms

# A name that is no integration is an error.
Type `lua "psh.use('nope')"` Sleep 500ms Enter Sleep 2s

Hide
Type `cd /` Enter
