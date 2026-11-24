# Evidence for M4 Z3: the directory stack, AUTO_PUSHD, `cd -N`, `~N` and `hash -d`. Record: docs/evidence/record.sh m4-dirstack

Output target/evidence/m4-dirstack.gif
Output target/evidence/m4-dirstack.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && cd "$(mktemp -d)" && mkdir a b c d && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 1s
Type "setopt AUTO_PUSHD PUSHD_SILENT" Sleep 300ms Enter Sleep 1s
Type "cd a" Sleep 300ms Enter Sleep 1s
Type "cd ../b" Sleep 300ms Enter Sleep 1s
Type "cd ../c" Sleep 300ms Enter Sleep 1s
Type "dirs -v" Sleep 300ms Enter Sleep 1s
Type "cd -2" Sleep 300ms Enter Sleep 1s
Type "dirs -p" Sleep 300ms Enter Sleep 1s
Type "cd ~1" Sleep 300ms Enter Sleep 1s
Type "dirs -p" Sleep 300ms Enter Sleep 1s
Type "pushd ../d" Sleep 300ms Enter Sleep 1s
Type "pushd" Sleep 300ms Enter Sleep 1s
Type "popd" Sleep 300ms Enter Sleep 1s
Type "dirs -p" Sleep 300ms Enter Sleep 1s
Type "hash -d work=/usr/bin" Sleep 300ms Enter Sleep 1s
Type "cd ~work" Sleep 300ms Enter Sleep 1s
Type "pwd" Sleep 300ms Enter Sleep 1s
Type "cd +9" Sleep 300ms Enter Sleep 1s
Type "bye=1" Sleep 300ms Ctrl+D Sleep 1500ms

Hide
Type `cd /` Enter
