# Evidence for M4 K2: nvm's unmodified completion, sdkman, the conda hook with a fake conda, `&>` and `==` in both modes. Record: docs/evidence/record.sh m4-compat
# Needs PUMICE_NVM, PUMICE_SDKMAN and PUMICE_CONDA (nix develop).

Output target/evidence/m4-compat.gif
Output target/evidence/m4-compat.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 35ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" R=$PWD && cd "$(mktemp -d)" && export TMP=$PWD && for f in sdkman conda; do sed "s|\${0%/\*}|$R/tests/compat/nvm|g" $R/tests/compat/fixtures/$f >$f.sh; done && clear` Enter
Show

Type "env -u PS1 psh" Sleep 300ms Enter Sleep 800ms
Type "PS1='psh> '" Sleep 300ms Enter Sleep 600ms
Type "nvm() { :; }; nvm_ls() { echo v18.2.0 v20.1.0; }; NVM_DIR=$PWD/nvm; mkdir -p nvm/alias" Sleep 300ms Enter Sleep 600ms
Type '. "$PUMICE_NVM/bash_completion"' Sleep 300ms Enter Sleep 1200ms
Type "nvm unin" Sleep 500ms Tab Sleep 2s
Ctrl+U Sleep 400ms
Type "nvm use v2" Sleep 500ms Tab Sleep 1500ms
Ctrl+U Sleep 400ms
Type "clear" Sleep 300ms Enter Sleep 600ms
Type ". ./sdkman.sh" Sleep 300ms Enter Sleep 2s
Type "sdk current" Sleep 300ms Enter Sleep 2s
Type "clear" Sleep 300ms Enter Sleep 600ms
Type ". ./conda.sh 2>/dev/null" Sleep 300ms Enter Sleep 1s
Type "conda activate" Sleep 300ms Enter Sleep 1s
Type "echo $CONDA_DEFAULT_ENV $CONDA_SHLVL" Sleep 300ms Enter Sleep 1s
Type "clear" Sleep 300ms Enter Sleep 600ms
Type "{ echo out; echo err >&2; } &>both; cat both" Sleep 300ms Enter Sleep 1s
Type "[ a == a ] && echo same" Sleep 300ms Enter Sleep 1s
Type "set -o posix; [ a == a ]; echo $?" Sleep 300ms Enter Sleep 1s
Type "echo out &>f; echo -e x" Sleep 300ms Enter Sleep 2500ms
Type "set +o posix; echo -e 'y\tz'" Sleep 300ms Enter Sleep 2s
Type `echo -e '\e[31mred\e[0m'` Sleep 300ms Enter Sleep 2s
Type "echo end" Sleep 300ms Enter Sleep 3s
Ctrl+D Sleep 1s

Hide
Type `cd /` Enter
