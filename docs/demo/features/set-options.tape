# Records docs/demo/features/set-options.gif: set -e, -u, -x and pipefail.
# Run from the repo root: make demos TAPES=docs/demo/features/set-options.tape

Output docs/demo/features/set-options.gif
Source docs/demo/features/_setup.tape

Hide
Type `rm ~/.pshrc` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `psh -c 'set -e; false; echo not reached'; echo "status $?" ` Sleep 400ms Enter Sleep 2s
Type `psh -c 'set -u; echo $nope'` Sleep 400ms Enter Sleep 2s
Type `psh -xc 'a=1; echo $((a + 1))'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'set -o pipefail; false | true; echo $?'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
