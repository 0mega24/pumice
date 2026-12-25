# Records docs/demo/features/bash-tests.gif: bash [[ ]] with globs and =~, (( )) and C-style for.
# Run from the repo root: make demos TAPES=docs/demo/features/bash-tests.tape

Output docs/demo/features/bash-tests.gif
Source docs/demo/features/_setup.tape

Hide
Type "clear" Enter
Sleep 500ms
Show

Type `psh -c '[[ $HOME == /* && -d $HOME ]] && echo absolute'` Sleep 400ms Enter Sleep 2s
Type `psh -c '[[ v1.22.3 =~ ^v([0-9]+)\.([0-9]+) ]] && echo ${BASH_REMATCH[2]}'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'for ((i = 0; i < 3; i++)); do (( i % 2 )) || echo even $i; done'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
