# Evidence for M4 K3b: `;;&`, `FUNCNAME`, `BASH_SOURCE`, `printf -v` with `%q`, `shopt`, and one error. Record: docs/evidence/record.sh m4-bashvars

Output target/evidence/m4-bashvars.gif
Output target/evidence/m4-bashvars.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 12ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" && mkdir -p /tmp/psh-m4-bashvars && cd /tmp/psh-m4-bashvars && echo 'where() { echo "${BASH_SOURCE[@]}"; }' > lib.sh && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
Type "case a.c in *.c) echo C;;& a*) echo starts with a;; esac" Sleep 300ms Enter Sleep 1s
Type `f() { echo "${FUNCNAME[@]}"; }; g() { f; }; g` Sleep 300ms Enter Sleep 1s
Type ". ./lib.sh; where" Sleep 300ms Enter Sleep 1s
Type `printf -v q %q "it's a file"; echo "$q"` Sleep 300ms Enter Sleep 1s
Type "shopt -s failglob nocasematch; [[ ABC == abc ]] && echo same" Sleep 300ms Enter Sleep 1s
Type "echo *.none" Sleep 300ms Enter Sleep 1s
Type "shopt -u progcomp" Sleep 300ms Enter Sleep 1s
Ctrl+D Sleep 1s

Hide
Type `cd / && rm -rf /tmp/psh-m4-bashvars` Enter Sleep 500ms
