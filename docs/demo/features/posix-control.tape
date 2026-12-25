# Records docs/demo/features/posix-control.gif: if, case, for, while, functions and an EXIT trap in a script file.
# Run from the repo root: make demos TAPES=docs/demo/features/posix-control.tape

Output docs/demo/features/posix-control.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' '#!/bin/sh' 'trap "echo bye" EXIT' 'greet() { echo "hello, $1"; }' 'for name in ann bob; do greet "$name"; done' 'n=0; while [ $n -lt 3 ]; do n=$((n + 1)); done; echo "n=$n"' 'case $(uname) in Linux) echo linux ;; *) echo other ;; esac' 'if [ -d /tmp ]; then echo tmp is there; fi' > script.sh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat script.sh` Sleep 400ms Enter Sleep 3500ms
Type `psh script.sh` Sleep 400ms Enter Sleep 3000ms
Sleep 2s

Hide
Source docs/demo/features/_end.tape
