# Evidence for psh-0tq.2: `--max-output` on a capped `printf`, a capped `yes`, and output under the cap. Record: docs/evidence/record.sh agent-output

Output target/evidence/agent-output.gif
Output target/evidence/agent-output.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 12ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && d=$(mktemp -d) && cd "$d" && clear` Enter
Show

# The recorder ignores SIGPIPE, which `yes` would inherit.
Type "env -u PS1 --default-signal=PIPE psh" Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
Type `psh --max-output 5 -c 'env printf 1234567890; echo "status $?"'` Sleep 300ms Enter Sleep 1500ms
Type `psh --max-output 6 -c 'yes; echo "status $?"'` Sleep 300ms Enter Sleep 1500ms
Type `psh --max-output 100 -c 'env echo under the cap; echo "status $?"'` Sleep 300ms Enter Sleep 1500ms
# The transcript stops where the screen scrolls, so the error case starts on a clear screen.
Type "clear" Sleep 300ms Enter Sleep 500ms
# The error case: a cut in JSON mode.
Type `psh --json-errors --max-output 5 -c 'env printf 1234567890'` Sleep 300ms Enter Sleep 1500ms
Ctrl+D Sleep 1s

Hide
Type `cd / && rm -rf "${d:?}"` Enter Sleep 500ms
