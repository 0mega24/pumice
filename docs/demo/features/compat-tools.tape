# Records docs/demo/features/compat-tools.gif: nvm and bash-completion load into psh with no change.
# Run from the repo root: make demos TAPES=docs/demo/features/compat-tools.tape

Output docs/demo/features/compat-tools.gif
Source docs/demo/features/_setup.tape

Hide
Type "clear" Enter
Sleep 500ms
Show

Type `psh -c '. "$PUMICE_NVM/nvm.sh"; nvm --version'` Sleep 400ms Enter Sleep 4000ms
Type `psh -c '. "$PUMICE_BASH_COMPLETION/bash_completion"; complete -p | wc -l'` Sleep 400ms Enter Sleep 4000ms
Sleep 2s

Hide
Source docs/demo/features/_end.tape
