# Records docs/demo/features/posix-expansions.gif: the parameter, arithmetic and command expansions of POSIX sh.
# Run from the repo root: make demos TAPES=docs/demo/features/posix-expansions.tape

Output docs/demo/features/posix-expansions.gif
Source docs/demo/features/_setup.tape

Hide
Type "clear" Enter
Sleep 500ms
Show

Type `psh -c 'f=photo.tar.gz; echo ${f%%.*} ${f#*.} ${#f}'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'unset x; echo ${x:-fallback}; : ${x:=now set}; echo $x'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'echo $((6 * 7)) $((1 << 4)) $(echo outer $(echo inner))'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'IFS=:; set -- $(echo a:b:c); echo $# fields, second is $2'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
