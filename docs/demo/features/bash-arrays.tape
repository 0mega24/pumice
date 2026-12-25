# Records docs/demo/features/bash-arrays.gif: bash indexed and associative arrays, slices and mapfile.
# Run from the repo root: make demos TAPES=docs/demo/features/bash-arrays.tape

Output docs/demo/features/bash-arrays.gif
Source docs/demo/features/_setup.tape

Hide
Type "clear" Enter
Sleep 500ms
Show

Type `psh -c 'a=(one two three); a+=(four); echo ${#a[@]} ${a[-1]} "${a[@]:1:2}"'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'declare -A age=([ann]=31 [bob]=27); echo ${age[ann]}; echo ${!age[@]}'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'mapfile -t L < <(printf "x\ny\n"); echo ${#L[@]} lines: ${L[*]}'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
