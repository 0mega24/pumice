# Evidence for M4 K1 bash completion: complete, compgen, the menu and nvm's completion. Record: docs/evidence/record.sh m4-complete
# Needs PUMICE_NVM (nix develop). `sed` changes the two forms that psh does not have.

Output target/evidence/m4-complete.gif
Output target/evidence/m4-complete.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && cd "$(mktemp -d)" && mkdir -p nvm/alias/lts && touch nvm/alias/default nvm/alias/stable nvm/alias/lts/argon && sed 's/&>/>/; s/ == / = /' "$PUMICE_NVM/bash_completion" >nvm-copy && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
Type "nvm() { :; }; nvm_ls() { echo v18.2.0 v20.1.0; }; NVM_DIR=$PWD/nvm" Sleep 300ms Enter Sleep 600ms
Type ". ./nvm-copy; complete -p nvm" Sleep 300ms Enter Sleep 1200ms
Type "nvm u" Sleep 500ms Tab Sleep 2s
Ctrl+U Sleep 400ms
Type "nvm alias " Sleep 500ms Tab Sleep 2s
Ctrl+U Sleep 400ms
Type "nvm use v2" Sleep 500ms Tab Sleep 1500ms
Ctrl+U Sleep 400ms
Type "clear" Sleep 300ms Enter Sleep 600ms
Type "complete -W 'apple apricot banana' fruit" Sleep 300ms Enter Sleep 800ms
Type "fruit ap" Sleep 500ms Tab Sleep 2s
Ctrl+U Sleep 400ms
Type "complete -p" Sleep 300ms Enter Sleep 1500ms
Type "compgen -W 'one two three' t" Sleep 300ms Enter Sleep 1200ms
Type "complete -p nosuch" Sleep 300ms Enter Sleep 1500ms
Type "compopt -o nospace" Sleep 300ms Enter Sleep 1500ms
Ctrl+D Sleep 1s

Hide
Type `cd /` Enter
