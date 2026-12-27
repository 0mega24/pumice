# Evidence for psh-wtx.7 (decision 0063): a failed fork in a script, with --json-errors and at the prompt, a shell with no memory, a built-in and a program past `ulimit -f`. Record: docs/evidence/record.sh clean-ends

Output target/evidence/clean-ends.gif
Output target/evidence/clean-ends.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 12ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && d=$(mktemp -d) && export HOME="$d" && unset XDG_CONFIG_HOME ENV && cd "$d" && mkdir -p .config/pumice && : >.config/pumice/config.lua && ulimit -c 0 && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
# No process can start under this limit, so the loop starts none.
Type `psh -c 'ulimit -p 1; trap "echo cleanup" EXIT; while :; do sleep 30 & done'; echo "status $?"` Sleep 300ms Enter Sleep 2500ms
Type `psh --json-errors -c 'ulimit -p 1; x=$(date)'; echo "status $?"` Sleep 300ms Enter Sleep 2500ms
Type `psh --rlimit as=300000000 -c 'x=a; while :; do x=$x$x; done'; echo "status $?"` Sleep 300ms Enter Sleep 1500ms
Type "clear" Enter Sleep 600ms
Type `(ulimit -f 1; printf %09999d 1 >f; echo "status $?, and the shell goes on")` Sleep 300ms Enter Sleep 1500ms
Type `(ulimit -f 1; head -c 9999 /dev/zero >f; echo "status $?")` Sleep 300ms Enter Sleep 1500ms
# At the prompt only the line ends.
Type "clear" Enter Sleep 600ms
Type `ulimit -S -p 1` Sleep 300ms Enter Sleep 600ms
Type `date; echo no` Sleep 300ms Enter Sleep 2500ms
Type `echo "status $?, still here"` Sleep 300ms Enter Sleep 1500ms
Ctrl+D Sleep 1s

Hide
Type `cd / && rm -rf "${d:?}"` Enter Sleep 500ms
