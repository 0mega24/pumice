# Records docs/demo/features/bash-strings.gif: bash parameter operators, $'...', printf -v, here-strings and brace expansion.
# Run from the repo root: make demos TAPES=docs/demo/features/bash-strings.tape

Output docs/demo/features/bash-strings.gif
Source docs/demo/features/_setup.tape

Hide
Type "clear" Enter
Sleep 500ms
Show

Type `psh -c 'v=banana; echo ${v//a/o} ${v^^} ${v:1:3}'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'v="a b"; echo ${v@Q}; printf -v pi "%.2f" 3.14159; echo $pi'` Sleep 400ms Enter Sleep 2s
Type `psh -c "echo \$'tab:\there'; tr a-z A-Z <<< loud; echo file{.c,.h} {1..4}" ` Sleep 400ms Enter Sleep 2s
Type `psh -c 'diff <(echo a) <(echo b)'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
