# Records docs/demo/features/bash-extras.gif: extglob, function NAME { }, case ;;&, shopt and FUNCNAME.
# Run from the repo root: make demos TAPES=docs/demo/features/bash-extras.tape

Output docs/demo/features/bash-extras.gif
Source docs/demo/features/_setup.tape

Hide
Type `mkdir w && cd w && touch main.rs lib.rs notes.md todo.txt` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `psh -c 'shopt -s extglob; echo !(*.rs)'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'function who { echo "in ${FUNCNAME[0]}"; }; who'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'case abc in a*) echo starts;;& *c) echo ends;; esac'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
