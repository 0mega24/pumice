# Evidence for 0066 (the prompt hooks of bash and zsh). Record: docs/evidence/record.sh shell-hooks

Output target/evidence/shell-hooks.gif
Output target/evidence/shell-hooks.txt

Set Shell "bash"
Set FontSize 24
Set LineHeight 1.0
Set Width 1120
Set Height 760
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 20ms

Hide
# The real zoxide and direnv.
Type `export PATH="$PWD/target/debug:$(nix build --no-link --print-out-paths nixpkgs#zoxide nixpkgs#direnv | sed 's,$,/bin,' | paste -sd:):$PATH"` Enter Sleep 15s
Type `d=$(mktemp -d) && export HOME="$d" && unset XDG_CONFIG_HOME XDG_DATA_HOME ENV PROMPT_COMMAND && cd "$d" && mkdir -p .config/pumice work/api && : >.config/pumice/config.lua` Enter
Type `echo 'export API=http://localhost:8080' >work/api/.envrc && direnv allow work/api && clear` Enter Sleep 1s
Show

# The lines of a README for bash.
Type `printf '%s\n' 'eval "$(zoxide init bash)"' 'eval "$(direnv hook bash)"' "PS1='%~ > '" | tee .pshrc` Sleep 300ms Enter Sleep 1200ms
Type "env -u PS1 psh" Sleep 300ms Enter Sleep 1s
Type "cd work/api" Sleep 300ms Enter Sleep 1500ms
Type "echo $API" Sleep 300ms Enter Sleep 1200ms
Type "cd /" Sleep 300ms Enter Sleep 1200ms
Type "echo ${API-gone}; z api" Sleep 300ms Enter Sleep 1500ms
Type "exit" Enter Sleep 600ms
Type "clear" Enter Sleep 300ms

# The lines for zsh, and hooks of the user: an error in one does not stop the shell.
Type `sed -i 's/bash)/zsh)/' .pshrc; cat .pshrc` Sleep 300ms Enter Sleep 1200ms
Type "env -u PS1 psh" Sleep 300ms Enter Sleep 1s
Type "z api; echo $API" Sleep 300ms Enter Sleep 1800ms
Type `preexec() { echo "run: $1"; }; precmd() { echo "status $?"; }` Sleep 300ms Enter Sleep 1s
Type "false" Sleep 300ms Enter Sleep 1s
Type `PROMPT_COMMAND='echo ('` Sleep 300ms Enter Sleep 1500ms
Type "echo still here" Sleep 300ms Enter Sleep 1800ms
Ctrl+D Sleep 1s
